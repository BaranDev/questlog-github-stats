//! The newsletter: who gets it, and sending it. An address is on the list as soon as it signs up, and leaving deletes
//! it. Kept in newsletter.json with no IP and no name. Sent over SMTP with the MAIL_* settings; without them nobody can
//! sign up, but everybody can still leave.
use crate::BoxError;
use crate::cache::IpBudget;
use crate::dates::now_secs;
use crate::letter::Letter;
use lettre::message::header::{Header, HeaderName, HeaderValue};
use lettre::message::{Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Address, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet, btree_map::Entry};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{Notify, mpsc};
use tokio::time::Instant;

/// The version of the sign-up people agreed to. Change it when its words or its steps change.
const CONSENT: &str = "2026-12-25";
const HOUR: Duration = Duration::from_secs(3600);
/// Sign-ups one network may make in an hour, and mails one mailbox may be sent by signing up.
const PER_NETWORK: usize = 5;
const PER_MAILBOX: usize = 3;
/// Suggestions from everybody together in an hour, and the letters one may have.
const SUGGESTIONS: usize = 40;
const LONGEST: usize = 2000;
/// Failures in a row that stop a letter: then it is the mail server, not an address.
const GIVE_UP: u32 = 3;
const WHERE: [&str; 9] = ["home", "builder", "cards", "year", "wiki", "guide", "newsletter", "status", "footer"];

/// The MAIL_* settings.
pub struct Settings {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub from: Mailbox,
    /// Mails an hour, all kinds together.
    pub per_hour: usize,
}

impl Settings {
    /// None when none is set. Some set and others missing is a mistake, named in the error. A server next door needs no
    /// username and password.
    pub fn from_env() -> Result<Option<Settings>, String> {
        let var = |k: &str| std::env::var(k).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        let names = ["MAIL_HOST", "MAIL_FROM", "MAIL_USERNAME", "MAIL_PASSWORD"];
        if names.iter().all(|k| var(k).is_none()) {
            return Ok(None);
        }
        let needed = if var("MAIL_HOST").is_some_and(|h| next_door(&h)) { 2 } else { 4 };
        let missing: Vec<&str> = names[..needed].iter().filter(|k| var(k).is_none()).copied().collect();
        if !missing.is_empty() {
            return Err(format!("{} not set", missing.join(", ")));
        }
        let [host, from, user, password] = names.map(|k| var(k).unwrap_or_default());
        let number = |k: &str, or: usize| var(k).map_or(Ok(or), |v| v.parse().map_err(|_| format!("{k} is not a number")));
        Ok(Some(Settings {
            host,
            port: u16::try_from(number("MAIL_PORT", 465)?).map_err(|_| "MAIL_PORT is not a port")?,
            user,
            password,
            from: from.parse().map_err(|e| format!("MAIL_FROM: {e}"))?,
            per_hour: number("MAIL_HOURLY_CAP", 200)?.max(2),
        }))
    }

    /// TLS from the start on 465 and 2465 (its stand-in where a host blocks 465), STARTTLS on any other port. Only a server next door may do without.
    fn transport(&self) -> Result<AsyncSmtpTransport<Tokio1Executor>, BoxError> {
        type Smtp = AsyncSmtpTransport<Tokio1Executor>;
        let local = next_door(&self.host);
        let b = match self.port {
            _ if local => Smtp::builder_dangerous(&self.host),
            465 | 2465 => Smtp::relay(&self.host)?,
            _ => Smtp::starttls_relay(&self.host)?,
        };
        let b = b.port(self.port).timeout(Some(Duration::from_secs(20)));
        Ok(if local { b } else { b.credentials(Credentials::new(self.user.clone(), self.password.clone())) }.build())
    }
}

/// On this machine or in the same Docker network: a name without a dot leads nowhere on the internet.
fn next_door(host: &str) -> bool {
    host == "127.0.0.1" || !host.contains('.')
}

struct Post {
    smtp: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
    /// Between two mails of a letter. A letter takes half of the hour's mails; the other half is for sign-ups.
    pause: Duration,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Reader {
    /// As typed; the list is keyed by the address in lower case.
    email: String,
    /// Opens the unsubscribe link. Works until the entry is deleted.
    key: String,
    /// The page they signed up on.
    from: String,
    consent: String,
    asked: u64,
    /// The newest letter they got, or that went out before they came.
    got: u64,
    /// Every mail they were sent, oldest first. Kept since 2.2.2.
    #[serde(default)]
    mails: Vec<Sent>,
}

/// A mail the mail server took for a reader.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sent {
    pub at: u64,
    pub subject: String,
}

/// A letter sent to everyone, or on its way.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Issue {
    /// When it started, which also numbers it.
    pub id: u64,
    pub letter: Letter,
    pub sent: usize,
    /// Addresses the mail server refused twice.
    pub failed: usize,
    pub done: Option<u64>,
    /// Why it is waiting: stopped by hand, or the mail server's words.
    pub paused: Option<String>,
}

#[derive(Default, Serialize, Deserialize)]
struct List {
    readers: BTreeMap<String, Reader>,
    issues: Vec<Issue>,
}

/// Someone on the list, as the admin page shows them.
#[derive(Serialize)]
pub struct Row {
    pub email: String,
    /// The page they signed up on.
    pub place: String,
    pub since: u64,
    pub mails: Vec<Sent>,
}

impl List {
    /// Remembers that a reader was sent a letter, unless they left meanwhile.
    fn note(&mut self, id: &str, letter: &Letter) {
        if let Some(r) = self.readers.get_mut(id) {
            r.mails.push(Sent { at: now_secs(), subject: letter.subject.clone() });
        }
    }
}

/// What the admin page shows.
#[derive(Serialize)]
pub struct Overview {
    pub open: bool,
    pub from: Option<String>,
    /// Newest first.
    pub readers: Vec<Row>,
    /// Newest first.
    pub issues: Vec<Issue>,
}

#[derive(Debug, PartialEq)]
pub enum Refused {
    /// No mail settings on this server.
    Closed,
    BadAddress,
    TooMany,
    /// Nothing written.
    Empty,
    /// The mail server did not take it.
    Failed,
}

#[derive(Clone, Copy, Debug)]
pub enum Steer {
    Stop,
    GoOn,
    End,
}

pub struct Newsletter {
    path: PathBuf,
    site: String,
    list: Mutex<List>,
    post: Option<Post>,
    networks: IpBudget,
    mailboxes: IpBudget,
    signups: IpBudget,
    suggestions: IpBudget,
    /// New readers to greet, after the page got its answer.
    out: mpsc::Sender<String>,
    /// Taken by `run`.
    waiting: Mutex<Option<mpsc::Receiver<String>>>,
    /// Addresses that failed once for the letter on its way: they go last, once more.
    retry: Mutex<HashSet<String>>,
    /// Refusals since the last mail that went through.
    failures: AtomicU32,
    wake: Notify,
}

#[derive(Clone)]
struct Unsubscribe(String);
#[derive(Clone)]
struct OneClick;

/// The header a mail program's own unsubscribe button uses (RFC 8058).
impl Header for Unsubscribe {
    fn name() -> HeaderName {
        HeaderName::new_from_ascii_str("List-Unsubscribe")
    }
    fn parse(s: &str) -> Result<Self, BoxError> {
        Ok(Unsubscribe(s.into()))
    }
    fn display(&self) -> HeaderValue {
        HeaderValue::dangerous_new_pre_encoded(Self::name(), self.0.clone(), self.0.clone())
    }
}

impl Header for OneClick {
    fn name() -> HeaderName {
        HeaderName::new_from_ascii_str("List-Unsubscribe-Post")
    }
    fn parse(_: &str) -> Result<Self, BoxError> {
        Ok(OneClick)
    }
    fn display(&self) -> HeaderValue {
        HeaderValue::new(Self::name(), "List-Unsubscribe=One-Click".into())
    }
}

/// 32 random bytes in hex.
fn new_key() -> String {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).expect("the system's random numbers");
    b.iter().map(|b| format!("{b:02x}")).collect()
}

/// The mailbox behind an address, for counting only: no +tag, and no dots at Gmail, which ignores them.
fn mailbox(email: &str) -> String {
    let (name, domain) = email.rsplit_once('@').unwrap_or((email, ""));
    let name = name.split('+').next().unwrap_or(name);
    match domain {
        "gmail.com" | "googlemail.com" => format!("{}@gmail.com", name.replace('.', "")),
        _ => format!("{name}@{domain}"),
    }
}

fn is_address(email: &str) -> bool {
    email.len() <= 254 && email.is_ascii() && email.parse::<Address>().is_ok_and(|a| a.domain().contains('.'))
}

/// Who asks, for counting: an IPv6 customer has a whole /64, so that is one.
fn network(ip: &str) -> String {
    match ip.parse::<std::net::Ipv6Addr>() {
        Ok(v6) => format!("{:x?}", &v6.segments()[..4]),
        Err(_) => ip.to_string(),
    }
}

impl Newsletter {
    /// Loads `<dir>/newsletter.json`. An unreadable list is an error: starting over would mail nobody and lose who left.
    pub fn open(dir: &Path, site: &str, settings: Option<Settings>) -> Result<Newsletter, BoxError> {
        let path = dir.join("newsletter.json");
        let list = match std::fs::read(&path) {
            Ok(b) => serde_json::from_slice(&b).map_err(|e| format!("{}: {e}", path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => List::default(),
            Err(e) => return Err(format!("{}: {e}", path.display()).into()),
        };
        let per_hour = settings.as_ref().map_or(2, |s| s.per_hour);
        let post = match settings {
            Some(s) => Some(Post { smtp: s.transport()?, from: s.from, pause: HOUR / (per_hour / 2) as u32 }),
            None => None,
        };
        let (out, waiting) = mpsc::channel(1000);
        Ok(Newsletter {
            path,
            site: site.trim_end_matches('/').to_string(),
            list: Mutex::new(list),
            post,
            networks: IpBudget::per(PER_NETWORK, HOUR),
            mailboxes: IpBudget::per(PER_MAILBOX, HOUR),
            signups: IpBudget::per(per_hour / 2, HOUR),
            suggestions: IpBudget::per(SUGGESTIONS, HOUR),
            out,
            waiting: Mutex::new(Some(waiting)),
            retry: Mutex::default(),
            failures: AtomicU32::new(0),
            wake: Notify::new(),
        })
    }

    /// Changes the list and writes it out before anyone else sees it.
    // ponytail: the whole file each time, fine for some thousand readers; a small database past that
    fn change<T>(&self, f: impl FnOnce(&mut List) -> T) -> T {
        let mut l = self.list.lock().unwrap();
        let t = f(&mut l);
        let tmp = self.path.with_extension("json.tmp");
        let saved = serde_json::to_vec(&*l).map_err(BoxError::from).and_then(|b| {
            std::fs::write(&tmp, b)?;
            Ok(std::fs::rename(&tmp, &self.path)?)
        });
        if let Err(e) = saved {
            crate::error!("news", "could not save the newsletter list: {e}");
        }
        t
    }

    /// Puts an address on the list and greets it. The answer is the same for a new address and one already on the list,
    /// so nobody can find out who reads the newsletter.
    pub fn subscribe(&self, email: &str, place: &str, ip: Option<&str>, now: u64) -> Result<(), Refused> {
        if self.post.is_none() {
            return Err(Refused::Closed);
        }
        if ip.is_some_and(|ip| !self.networks.take(&network(ip))) {
            return Err(Refused::TooMany);
        }
        let email = email.trim();
        if !is_address(email) {
            return Err(Refused::BadAddress);
        }
        let id = email.to_ascii_lowercase();
        if !self.mailboxes.take(&mailbox(&id)) {
            return Err(Refused::TooMany);
        }
        if !self.signups.take("") {
            crate::warn!("news", "a sign-up was turned away: the hour's share of mails for sign-ups is used up");
            return Err(Refused::TooMany);
        }
        let place = if WHERE.contains(&place) { place } else { "other" };
        let new = self.change(|l| {
            let got = l.issues.iter().map(|i| i.id).max().unwrap_or(0);
            let Entry::Vacant(free) = l.readers.entry(id.clone()) else { return false };
            free.insert(Reader {
                email: email.into(),
                key: new_key(),
                from: place.into(),
                consent: CONSENT.into(),
                asked: now,
                got,
                mails: Vec::new(),
            });
            true
        });
        if new {
            crate::info!("news", "a new reader signed up");
            if self.out.try_send(id).is_err() {
                crate::warn!("news", "a greeting was dropped: too many are waiting");
            }
        }
        Ok(())
    }

    /// Deletes the address `key` belongs to. True when there was one.
    pub fn unsubscribe(&self, key: &str) -> bool {
        self.leave(|r| r.key == key)
    }

    /// Deletes an address by hand, for someone who wrote in, or a mailbox that is gone.
    pub fn remove(&self, email: &str) -> bool {
        self.leave(|r| r.email.eq_ignore_ascii_case(email.trim()))
    }

    fn leave(&self, who: impl Fn(&Reader) -> bool) -> bool {
        if !self.known(&who) {
            return false;
        }
        self.change(|l| l.readers.retain(|_, r| !who(r)));
        crate::info!("news", "a reader left; their address is deleted");
        true
    }

    /// Looked up before a change, so a wrong key never costs a write.
    fn known(&self, who: impl Fn(&Reader) -> bool) -> bool {
        self.list.lock().unwrap().readers.values().any(who)
    }

    pub fn overview(&self) -> Overview {
        let l = self.list.lock().unwrap();
        let row = |r: &Reader| Row { email: r.email.clone(), place: r.from.clone(), since: r.asked, mails: r.mails.clone() };
        let mut readers: Vec<Row> = l.readers.values().map(row).collect();
        readers.sort_by_key(|r| std::cmp::Reverse(r.since));
        Overview {
            open: self.post.is_some(),
            from: self.post.as_ref().map(|p| p.from.to_string()),
            readers,
            issues: l.issues.iter().rev().cloned().collect(),
        }
    }

    /// The HTML of a letter as a reader gets it; its unsubscribe link leads to the page without a key.
    pub fn preview(&self, letter: &Letter) -> String {
        letter.mail(&self.site, &self.unsubscribe_link("")).html
    }

    /// Starts sending a letter to everyone on the list. Returns how many that is.
    pub fn send(&self, letter: Letter, now: u64) -> Result<usize, &'static str> {
        if self.post.is_none() {
            return Err("Mail is not set up on this server.");
        }
        if let Some(why) = letter.problem() {
            return Err(why);
        }
        let n = self.change(|l| {
            if l.issues.iter().any(|i| i.done.is_none()) {
                return Err("Another letter is still on its way.");
            }
            let n = l.readers.len();
            if n == 0 {
                return Err("Nobody has signed up yet, so there is nobody to send it to.");
            }
            let id = now.max(l.issues.last().map_or(0, |i| i.id + 1));
            l.issues.push(Issue { id, letter, sent: 0, failed: 0, done: None, paused: None });
            Ok(n)
        })?;
        crate::info!("news", "a letter is on its way to {n} readers");
        self.retry.lock().unwrap().clear();
        self.wake.notify_one();
        Ok(n)
    }

    /// Stops the letter on its way, lets it go on, or ends it where it is.
    pub fn steer(&self, to: Steer, now: u64) {
        self.change(|l| {
            let Some(i) = l.issues.iter_mut().find(|i| i.done.is_none()) else { return };
            match to {
                Steer::Stop => i.paused = Some("Stopped by hand.".into()),
                Steer::GoOn => i.paused = None,
                Steer::End => i.done = Some(now),
            }
        });
        self.wake.notify_one();
    }

    /// Mails what a visitor wrote to the owner, at the sender's own address when `owner` is None. An answer goes to
    /// `email`, which may be empty. Nothing of it is kept or logged.
    pub async fn suggest(&self, owner: Option<&str>, words: &str, email: &str, place: &str, ip: Option<&str>) -> Result<(), Refused> {
        let post = self.post.as_ref().ok_or(Refused::Closed)?;
        let words: String = words.chars().filter(|c| *c == '\n' || !c.is_control()).take(LONGEST).collect();
        let (words, email) = (words.trim(), email.trim());
        if words.is_empty() {
            return Err(Refused::Empty);
        }
        if !email.is_empty() && !is_address(email) {
            return Err(Refused::BadAddress);
        }
        if ip.is_some_and(|ip| !self.networks.take(&format!("suggest {}", network(ip)))) || !self.suggestions.take("") {
            return Err(Refused::TooMany);
        }
        let place = if WHERE.contains(&place) { place } else { "other" };
        let start: String = words.lines().next().unwrap_or_default().chars().take(60).collect();
        let from = if email.is_empty() { "no address, so no answer possible" } else { email };
        let mail = || -> Result<Message, BoxError> {
            let to = owner.map_or(Ok(post.from.email.clone()), str::parse)?;
            let mut m = Message::builder()
                .from(post.from.clone())
                .to(Mailbox::new(None, to))
                .subject(format!("questlog suggestion: {start}"))
                .message_id(Some(format!("<{}@{}>", &new_key()[..32], post.from.email.domain())));
            if !email.is_empty() {
                m = m.reply_to(Mailbox::new(None, email.parse()?));
            }
            Ok(m.singlepart(SinglePart::plain(format!("{words}\n\n--\nFrom: {from}\nPage: {place}\n")))?)
        };
        let sent = match mail() {
            Ok(m) => post.smtp.send(m).await.map(|_| ()).map_err(BoxError::from),
            Err(e) => Err(e),
        };
        match sent {
            Ok(()) => crate::info!("news", "a suggestion was mailed to the owner"),
            Err(e) => {
                crate::error!("news", "a suggestion could not be mailed: {}", hide(&hide(&e.to_string(), email), owner.unwrap_or_default()));
                return Err(Refused::Failed);
            }
        }
        Ok(())
    }

    /// Sends one letter to one address right now, as a test. The sender's own address when `to` is None.
    pub async fn test(&self, letter: &Letter, to: Option<&str>) -> Result<String, String> {
        let post = self.post.as_ref().ok_or("Mail is not set up on this server.")?;
        let to = to.map_or_else(|| post.from.email.to_string(), str::to_string);
        let letter = Letter { subject: format!("Test: {}", letter.subject.replace(['\r', '\n'], " ")), ..letter.clone() };
        self.mail(&to, "", &letter).await.map_err(|e| e.to_string())?;
        Ok(to)
    }

    fn unsubscribe_link(&self, key: &str) -> String {
        let part = if key.is_empty() { String::new() } else { format!("#t={key}") };
        format!("{}/newsletter/unsubscribe{part}", self.site)
    }

    async fn mail(&self, to: &str, key: &str, letter: &Letter) -> Result<(), BoxError> {
        let post = self.post.as_ref().ok_or("mail is not set up")?;
        let body = letter.mail(&self.site, &self.unsubscribe_link(key));
        let mut m = Message::builder()
            .from(post.from.clone())
            .to(Mailbox::new(None, to.parse()?))
            .subject(&letter.subject)
            .message_id(Some(format!("<{}@{}>", &new_key()[..32], post.from.email.domain())));
        if !key.is_empty() {
            m = m.header(Unsubscribe(format!("<{}/api/newsletter/unsubscribe/one-click?t={key}>", self.site))).header(OneClick);
        }
        post.smtp.send(m.multipart(MultiPart::alternative_plain_html(body.text, body.html))?).await?;
        Ok(())
    }

    /// Sends what waits, one mail at a time, for as long as the server runs: sign-up mails at once, a letter's at its pace.
    pub async fn run(self: Arc<Self>) {
        let (Some(post), Some(mut waiting)) = (&self.post, self.waiting.lock().unwrap().take()) else { return };
        let mut next = Instant::now();
        loop {
            let on_its_way = self.list.lock().unwrap().issues.iter().any(|i| i.done.is_none() && i.paused.is_none());
            tokio::select! {
                biased;
                Some(id) = waiting.recv() => self.greet(&id).await,
                () = self.wake.notified() => {}
                () = tokio::time::sleep_until(next), if on_its_way => {
                    self.next_reader().await;
                    next = Instant::now() + post.pause;
                }
            }
        }
    }

    async fn greet(&self, id: &str) {
        // gone meanwhile: nothing to send
        let Some(r) = self.list.lock().unwrap().readers.get(id).cloned() else { return };
        let letter = Letter::welcome();
        match self.mail(&r.email, &r.key, &letter).await {
            Ok(()) => self.change(|l| l.note(id, &letter)),
            Err(e) => crate::warn!("news", "a greeting was not sent: {}", hide(&e.to_string(), &r.email)),
        }
    }

    /// Sends the letter on its way to one more reader. They are marked before the mail goes out, so a crash can cost
    /// someone a letter but never sends it to them twice.
    async fn next_reader(&self) {
        let step = self.change(|l| {
            let retry = self.retry.lock().unwrap();
            let issue = l.issues.iter_mut().find(|i| i.done.is_none() && i.paused.is_none())?;
            let mut left = l.readers.iter_mut().filter(|(_, r)| r.got < issue.id).collect::<Vec<_>>();
            left.sort_by_key(|(id, _)| retry.contains(*id));
            let Some((id, r)) = left.into_iter().next() else {
                issue.done = Some(now_secs());
                crate::info!("news", "the letter \"{}\" is out: {} sent, {} refused", issue.letter.subject, issue.sent, issue.failed);
                return None;
            };
            let before = std::mem::replace(&mut r.got, issue.id);
            Some((issue.id, issue.letter.clone(), id.clone(), r.clone(), before))
        });
        let Some((issue, letter, id, reader, before)) = step else { return };
        let result = self.mail(&reader.email, &reader.key, &letter).await;
        self.change(|l| {
            let Some(i) = l.issues.iter_mut().find(|i| i.id == issue) else { return };
            let Err(e) = result else {
                i.sent += 1;
                self.failures.store(0, Relaxed);
                l.note(&id, &letter);
                return;
            };
            let why = hide(&e.to_string(), &reader.email);
            crate::warn!("news", "a letter was refused: {why}");
            // the first time an address fails it goes last, once more; the second time it is counted and left out
            let fresh = self.retry.lock().unwrap().insert(id.clone());
            let row = self.failures.load(Relaxed) + u32::from(fresh);
            // several addresses in a row, or nobody reached at all: that is the mail server, so nobody is left out
            let stop = row >= GIVE_UP || (!fresh && i.sent == 0);
            self.failures.store(if stop { 0 } else { row }, Relaxed);
            if stop {
                i.paused = Some(why);
                if i.sent == 0 {
                    self.retry.lock().unwrap().clear();
                }
            }
            if fresh || stop {
                l.readers.get_mut(&id).map(|r| r.got = before);
            } else {
                i.failed += 1;
            }
        });
    }
}

/// Mail servers quote the address in their answers; the log never has one.
fn hide(said: &str, email: &str) -> String {
    if email.is_empty() {
        return said.to_string();
    }
    said.replace(email, "(address)").replace(&email.to_ascii_lowercase(), "(address)")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::temp_dir;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    type Inbox = Arc<Mutex<Vec<(String, String)>>>;

    /// A mail server that keeps what it gets as (address, mail), and refuses addresses with `refuse` in them.
    async fn server(refuse: &'static str) -> (u16, Inbox) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let (port, inbox) = (listener.local_addr().unwrap().port(), Inbox::default());
        let kept = inbox.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let kept = kept.clone();
                tokio::spawn(async move {
                    let (read, mut write) = stream.into_split();
                    let mut lines = BufReader::new(read).lines();
                    write.write_all(b"220 test\r\n").await.unwrap();
                    let (mut to, mut mail) = (String::new(), None::<String>);
                    while let Ok(Some(line)) = lines.next_line().await {
                        let say = match &mut mail {
                            Some(m) if line == "." => {
                                kept.lock().unwrap().push((to.clone(), m.replace("=\r\n", "").replace("=3D", "=")));
                                mail = None;
                                "250 kept"
                            }
                            Some(m) => {
                                m.push_str(&line);
                                m.push_str("\r\n");
                                continue;
                            }
                            None if line.starts_with("RCPT") => {
                                to = line.split(['<', '>']).nth(1).unwrap().to_string();
                                if to.contains(refuse) { "550 no such mailbox" } else { "250 ok" }
                            }
                            None if line == "DATA" => {
                                mail = Some(String::new());
                                "354 go on"
                            }
                            None => "250 ok",
                        };
                        if write.write_all(format!("{say}\r\n").as_bytes()).await.is_err() {
                            return;
                        }
                    }
                });
            }
        });
        (port, inbox)
    }

    fn settings(port: u16) -> Settings {
        let from = "questlog <hello@questlog.test>".parse().unwrap();
        // a letter's mails then go out 10 ms apart
        Settings { host: "127.0.0.1".into(), port, user: "u".into(), password: "p".into(), from, per_hour: 720_000 }
    }

    fn open(dir: &Path, port: u16) -> Arc<Newsletter> {
        let n = Arc::new(Newsletter::open(dir, "https://questlog.cc/", Some(settings(port))).unwrap());
        tokio::spawn(n.clone().run());
        n
    }

    fn dir(name: &str) -> PathBuf {
        let dir = temp_dir(name);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    async fn until(what: &str, mut done: impl FnMut() -> bool) {
        for _ in 0..500 {
            if done() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("never: {what}");
    }

    fn key(n: &Newsletter, id: &str) -> String {
        n.list.lock().unwrap().readers[id].key.clone()
    }

    fn join(n: &Newsletter, emails: &[&str]) {
        for e in emails {
            n.subscribe(e, "home", None, 1000).unwrap();
        }
    }

    /// What a reader was sent, as the admin page shows it.
    fn subjects(n: &Newsletter, email: &str) -> Vec<String> {
        let row = n.overview().readers.into_iter().find(|r| r.email == email).unwrap();
        row.mails.into_iter().map(|m| m.subject).collect()
    }

    fn letter() -> Letter {
        Letter { subject: "News".into(), text: "Something new.".into(), ..Default::default() }
    }

    #[tokio::test]
    async fn someone_signs_up_is_greeted_and_leaves() {
        let (port, inbox) = server("nobody").await;
        let dir = dir("news-trip");
        let n = open(&dir, port);
        n.subscribe(" Ana@Example.com ", "home", Some("1.2.3.4"), 1000).unwrap();
        let row = n.overview().readers.remove(0);
        assert_eq!((row.email.as_str(), row.place.as_str(), row.since), ("Ana@Example.com", "home", 1000), "on the list at once");
        until("the greeting", || inbox.lock().unwrap().len() == 1).await;
        let (to, mail) = inbox.lock().unwrap()[0].clone();
        let k = key(&n, "ana@example.com");
        assert_eq!(to, "Ana@Example.com");
        until("it is noted", || subjects(&n, "Ana@Example.com") == ["Welcome to questlog"]).await;
        assert!(mail.contains("Subject: Welcome to questlog") && mail.contains(&format!("https://questlog.cc/newsletter/unsubscribe#t={k}")), "{mail}");
        assert!(mail.contains(&format!("List-Unsubscribe: <https://questlog.cc/api/newsletter/unsubscribe/one-click?t={k}>\r\n")), "{mail}");
        assert!(mail.contains("List-Unsubscribe-Post: List-Unsubscribe=One-Click\r\n") && mail.contains("@questlog.test>"));
        n.subscribe("ana@example.com", "home", None, 9000).unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!((inbox.lock().unwrap().len(), key(&n, "ana@example.com")), (1, k.clone()), "a reader is not greeted twice");

        assert!(!n.unsubscribe("nope") && !n.unsubscribe(""));
        assert!(n.unsubscribe(&k) && !n.unsubscribe(&k));
        assert!(!std::fs::read_to_string(dir.join("newsletter.json")).unwrap().to_lowercase().contains("ana"), "nothing is kept");
    }

    #[tokio::test]
    async fn a_suggestion_reaches_the_owner_and_answers_go_to_who_wrote_it() {
        let (port, inbox) = server("nobody").await;
        let dir = dir("news-suggest");
        let n = open(&dir, port);
        let owner = Some("owner@example.com");
        n.suggest(owner, " A desert scene?\r\nBcc: x@example.com\n", "ana@example.com", "builder", Some("1.2.3.4")).await.unwrap();
        let (to, mail) = inbox.lock().unwrap()[0].clone();
        assert_eq!(to, "owner@example.com");
        assert!(mail.contains("Subject: questlog suggestion: A desert scene?\r\n") && mail.contains("Reply-To: ana@example.com\r\n"), "{mail}");
        let (head, body) = mail.split_once("\r\n\r\n").unwrap();
        assert!(!head.contains("Bcc") && body.contains("Bcc: x@example.com") && body.contains("Page: builder"), "words stay words: {mail}");

        n.suggest(None, "Hi", "", "moon", None).await.unwrap();
        let (to, mail) = inbox.lock().unwrap()[1].clone();
        assert!(to == "hello@questlog.test" && !mail.contains("Reply-To") && mail.contains("Page: other"), "{mail}");

        assert_eq!(n.suggest(owner, " \n ", "", "home", None).await, Err(Refused::Empty));
        assert_eq!(n.suggest(owner, "Hi", "ana", "home", None).await, Err(Refused::BadAddress));
        assert_eq!(n.suggest(Some("nobody@example.com"), "Hi", "", "home", None).await, Err(Refused::Failed));
        for _ in 1..PER_NETWORK {
            n.suggest(owner, "Hi", "", "home", Some("1.2.3.4")).await.unwrap();
        }
        assert_eq!(n.suggest(owner, "Hi", "", "home", Some("1.2.3.4")).await, Err(Refused::TooMany), "one network");
        assert!(!dir.join("newsletter.json").exists(), "nothing is kept");
    }

    #[test]
    fn only_a_mail_server_next_door_goes_without_tls() {
        assert!(["localhost", "::1", "127.0.0.1", "mail-questlog"].into_iter().all(next_door));
        assert!(!["smtp.example.com", "10.0.0.5", "127.0.0.1.example.com", "mail.internal"].into_iter().any(next_door));
    }

    #[tokio::test]
    async fn sign_ups_are_checked_and_limited() {
        let (port, inbox) = server("nobody").await;
        let n = open(&dir("news-limits"), port);
        let inbox_has = |n: usize| inbox.lock().unwrap().len() == n;
        for bad in ["", "ana", "ana@localhost", "a b@example.com", "ana@example.com\r\nBcc: x@example.com", "ana@exa\u{0}mple.com"] {
            assert_eq!(n.subscribe(bad, "home", None, 1000), Err(Refused::BadAddress), "{bad:?}");
        }
        n.subscribe("a.na+1@gmail.com", "nowhere", None, 1000).unwrap();
        n.subscribe("a.na+1@gmail.com", "home", None, 1100).unwrap();
        n.subscribe("ana@googlemail.com", "home", None, 1000).unwrap();
        assert_eq!(n.subscribe("an.a@gmail.com", "home", None, 1000), Err(Refused::TooMany), "one mailbox");
        for i in 0..PER_NETWORK {
            n.subscribe(&format!("p{i}@example.com"), "home", Some(&format!("2001:db8:1:2::{i}")), 1000).unwrap();
        }
        assert_eq!(n.subscribe("p9@example.com", "home", Some("2001:db8:1:2:ffff::1"), 1000), Err(Refused::TooMany), "one network");
        until("the greetings", || inbox_has(7)).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert!(inbox_has(7) && n.overview().readers.len() == 7, "asked again: on the list once, greeted once");

        // the hour's share for sign-ups is half of the cap; past it nobody is added without a greeting
        let few = Newsletter::open(&dir("news-few"), "https://questlog.cc", Some(Settings { per_hour: 4, ..settings(port) })).unwrap();
        let ask = |e: &str| few.subscribe(e, "home", None, 1000);
        assert_eq!([ask("a@example.com"), ask("b@example.com"), ask("c@example.com")], [Ok(()), Ok(()), Err(Refused::TooMany)]);
        assert_eq!((ask("a@example.com"), few.overview().readers.len()), (Err(Refused::TooMany), 2), "the same answer for a reader");

        let closed = Newsletter::open(&dir("news-closed"), "https://questlog.cc", None).unwrap();
        assert_eq!(closed.subscribe("ana@example.com", "home", None, 1000), Err(Refused::Closed));
    }

    #[tokio::test]
    async fn a_letter_reaches_every_reader_once_even_over_a_restart() {
        let (port, inbox) = server("gone").await;
        let dir = dir("news-letter");
        let all: Vec<String> = (0..30).map(|i| format!("r{i}@example.com")).collect();
        {
            let n = Arc::new(Newsletter::open(&dir, "https://questlog.cc", Some(settings(port))).unwrap());
            join(&n, &all.iter().map(String::as_str).chain(["gone@example.com"]).collect::<Vec<_>>());
            assert_eq!(n.send(Letter::version(), 2000), Err("Some parts in {{ }} are still to be filled in."));
            assert_eq!(n.send(letter(), 2000), Ok(31));
            assert_eq!(n.send(letter(), 2001), Err("Another letter is still on its way."));
            for _ in 0..10 {
                n.next_reader().await;
            }
        }
        let n = open(&dir, port);
        until("the letter is out", || n.overview().issues[0].done.is_some()).await;
        let issue = n.overview().issues[0].clone();
        assert_eq!((issue.sent, issue.failed), (30, 1));
        assert!(all.iter().all(|e| subjects(&n, e) == ["News"]) && subjects(&n, "gone@example.com").is_empty(), "kept over a restart");
        let mut got: Vec<String> = inbox.lock().unwrap().iter().map(|(to, _)| to.clone()).collect();
        got.sort();
        let mut want = all.clone();
        want.sort();
        assert_eq!(got, want);

        // someone new does not get the old letter, and the next one reaches them too
        n.subscribe("late@example.com", "home", None, 1500).unwrap();
        assert_eq!(n.overview().readers[0].email, "late@example.com", "the newest is first");
        assert_eq!(n.send(letter(), 2000), Ok(32));
        until("the next letter is out", || n.overview().issues[0].done.is_some()).await;
        assert_eq!(n.overview().issues[0].sent, 31);
    }

    #[tokio::test]
    async fn a_mail_server_that_refuses_everyone_stops_the_letter_and_loses_nobody() {
        let (port, inbox) = server("@").await;
        let dir = dir("news-refused");
        let n = open(&dir, port);
        join(&n, &["a@example.com", "b@example.com"]);
        n.send(letter(), 2000).unwrap();
        until("it stops", || n.overview().issues[0].paused.is_some()).await;
        let issue = n.overview().issues[0].clone();
        assert_eq!((issue.sent, issue.failed, issue.done), (0, 0, None));
        assert!(issue.paused.unwrap().contains("no such mailbox") && inbox.lock().unwrap().is_empty());

        // the server is mended: everyone still gets it
        let (port, inbox) = server("nobody").await;
        let n = open(&dir, port);
        n.steer(Steer::GoOn, 3000);
        until("it is out", || n.overview().issues[0].done.is_some()).await;
        assert_eq!((n.overview().issues[0].sent, inbox.lock().unwrap().len()), (2, 2));
        assert_eq!(n.test(&letter(), None).await.as_deref(), Ok("hello@questlog.test"));
        assert!(inbox.lock().unwrap()[2].1.contains("Subject: Test: News"));
    }
}
