//! The newsletter's letters: their parts, the ones in letters/, and what a mail made of one says. Every letter goes
//! through `mail`, so every mail ends with the same unsubscribe link.
use serde::{Deserialize, Serialize};

const LAYOUT: &str = include_str!("../letters/layout.html");
const CONFIRM: &str = include_str!("../letters/confirm.md");
const WELCOME: &str = include_str!("../letters/welcome.md");
const VERSION: &str = include_str!("../letters/version.md");
const NEWS: &str = include_str!("../letters/news.md");

const WHY: &str = "You get this email because this address was entered on questlog.cc to get questlog news.";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Letter {
    pub subject: String,
    /// What an inbox shows after the subject.
    pub preview: String,
    /// The painting at the top: `post`, a README banner or a scene.
    pub picture: String,
    /// Drawn on the painting.
    pub title: String,
    /// Paragraphs with an empty line between them; `## ` for a heading, `- ` for a list, and **bold**, `code` and
    /// [words](https://...) inside a line.
    pub text: String,
    /// The words on the button and where it leads; no words, no button.
    pub button: String,
    pub link: String,
}

/// What a mail says, as HTML and as plain text.
pub struct Mail {
    pub html: String,
    pub text: String,
}

impl Letter {
    /// A file of letters/: `key: value` lines, an empty line, then the text.
    fn parse(file: &str) -> Letter {
        let file = file.replace("\r\n", "\n");
        let (head, text) = file.split_once("\n\n").expect("a head and a text");
        let mut l = Letter { text: text.trim().to_string(), ..Default::default() };
        for (key, value) in head.lines().filter_map(|line| line.split_once(": ")) {
            let slot = match key {
                "subject" => &mut l.subject,
                "preview" => &mut l.preview,
                "picture" => &mut l.picture,
                "title" => &mut l.title,
                "button" => &mut l.button,
                "link" => &mut l.link,
                _ => panic!("letters have no {key}"),
            };
            *slot = value.trim().to_string();
        }
        l
    }

    /// Asks a new address to confirm itself, at `link`.
    pub fn confirm(link: String) -> Letter {
        Letter { link, ..Letter::parse(CONFIRM) }
    }

    /// Greets someone who just confirmed.
    pub fn welcome() -> Letter {
        Letter::parse(WELCOME)
    }

    /// Announces this version; what is new is still to be filled in.
    pub fn version() -> Letter {
        Letter::parse(&VERSION.replace("{{version}}", {
            let v = env!("CARGO_PKG_VERSION");
            v.strip_suffix(".0").unwrap_or(v)
        }))
    }

    pub fn news() -> Letter {
        Letter::parse(NEWS)
    }

    /// Why this letter can't be sent yet, in words for the person writing it.
    pub fn problem(&self) -> Option<&'static str> {
        let parts = [&self.subject, &self.preview, &self.title, &self.text, &self.button, &self.link];
        if self.subject.trim().is_empty() || self.text.trim().is_empty() {
            Some("A letter needs a subject and a text.")
        } else if self.subject.contains(['\r', '\n']) {
            Some("The subject must be one line.")
        } else if parts.iter().any(|p| p.contains("{{")) {
            Some("Some parts in {{ }} are still to be filled in.")
        } else if !self.button.trim().is_empty() && !web(&self.link) {
            Some("The button needs a link that starts with https://")
        } else {
            None
        }
    }

    /// The mail for one reader; `unsubscribe` is their own link, and `site` where the pictures and links lead.
    pub fn mail(&self, site: &str, unsubscribe: &str) -> Mail {
        let picture = reqwest::Url::parse_with_params(&format!("{site}/letters/{}.gif", self.picture), [("title", &self.title)]);
        let (mut body, mut text) = (String::new(), String::new());
        for block in self.text.replace("\r\n", "\n").split("\n\n").map(str::trim).filter(|b| !b.is_empty()) {
            body.push_str(&html_block(block));
            text.push_str(&plain(block));
            text.push_str("\n\n");
        }
        let mut button = String::new();
        if !self.button.trim().is_empty() {
            button = plate(&self.button, &self.link);
            text.push_str(&format!("{}: {}\n\n", self.button, self.link));
        }
        text.push_str(&format!("--\n{WHY}\nUnsubscribe: {unsubscribe}\n"));
        let html = fill(
            LAYOUT,
            &[
                ("subject", &escape(&self.subject)),
                ("preview", &escape(&self.preview)),
                ("title", &escape(if self.title.is_empty() { "questlog" } else { &self.title })),
                ("picture", &escape(&picture.map(String::from).unwrap_or_default())),
                ("site", &escape(site)),
                ("why", WHY),
                ("body", &body),
                ("button", &button),
                ("unsubscribe", &escape(unsubscribe)),
            ],
        );
        let title = if self.title.is_empty() { String::new() } else { format!("{}\n\n", self.title) };
        Mail { html, text: title + &text }
    }
}

/// `{{key}}` in the layout becomes its value. One pass, so a value that happens to contain `{{` stays as it is.
fn fill(layout: &str, values: &[(&str, &str)]) -> String {
    let mut parts = layout.split("{{");
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let (key, rest) = part.split_once("}}").expect("a closed key");
        out.push_str(values.iter().find(|(k, _)| *k == key).unwrap_or_else(|| panic!("no value for {key}")).1);
        out.push_str(rest);
    }
    out
}

fn web(link: &str) -> bool {
    link.starts_with("https://") || link.starts_with("http://")
}

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

fn html_block(block: &str) -> String {
    let first = block.lines().next().unwrap_or_default();
    if let Some(words) = first.strip_prefix("## ") {
        let rest = block[first.len()..].trim();
        let heading = format!("<h2 style=\"margin:26px 0 10px;font-size:22px;line-height:1.25;color:#f5dea0\">{}</h2>\n", inline(words));
        return if rest.is_empty() { heading } else { heading + &html_block(rest) };
    }
    if block.lines().all(|l| l.starts_with("- ")) {
        let rows: String = block
            .lines()
            .map(|l| {
                // a square bullet, one pixel of the paintings
                format!(
                    "<tr><td width=\"22\" valign=\"top\" style=\"width:22px;min-width:22px;padding:10px 0 0\"><table role=\"presentation\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\"><tr><td width=\"8\" height=\"8\" bgcolor=\"#f8a03a\" style=\"width:8px;height:8px;font-size:0;line-height:0;background:#f8a03a\">&nbsp;</td></tr></table></td><td style=\"padding:0 0 12px;font-family:'Trebuchet MS',Verdana,sans-serif;font-size:17px;line-height:1.55;color:#f7ecd0\">{}</td></tr>\n",
                    inline(&l[2..])
                )
            })
            .collect();
        return format!("<table role=\"presentation\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\" style=\"margin:0 0 6px\">\n{rows}</table>\n");
    }
    let lines: Vec<String> = block.lines().map(inline).collect();
    format!("<p style=\"margin:0 0 16px\">{}</p>\n", lines.join("<br>\n"))
}

/// **bold**, `code` and [words](link) in one line, everything else as plain words.
fn inline(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find(['*', '`', '[']) {
        out.push_str(&escape(&rest[..at]));
        rest = &rest[at..];
        let made = if let Some((words, after)) = rest.strip_prefix("**").and_then(|r| r.split_once("**")) {
            Some((format!("<strong style=\"color:#f5dea0\">{}</strong>", inline(words)), after))
        } else if let Some((words, after)) = rest.strip_prefix('`').and_then(|r| r.split_once('`')) {
            Some((format!("<code style=\"padding:1px 5px;font-family:Consolas,Menlo,monospace;font-size:15px;background:#251a14\">{}</code>", escape(words)), after))
        } else {
            link(rest).map(|(words, to, after)| {
                (format!("<a href=\"{}\" target=\"_blank\" style=\"color:#f5dea0;text-decoration:underline\">{}</a>", escape(to), escape(words)), after)
            })
        };
        match made {
            Some((html, after)) => {
                out.push_str(&html);
                rest = after;
            }
            None => {
                out.push_str(&escape(&rest[..1]));
                rest = &rest[1..];
            }
        }
    }
    out + &escape(rest)
}

/// `[words](https://...)` at the start of `s`: the words, the link, and what follows.
fn link(s: &str) -> Option<(&str, &str, &str)> {
    let (words, rest) = s.strip_prefix('[')?.split_once("](")?;
    let (to, after) = rest.split_once(')')?;
    web(to).then_some((words, to, after))
}

/// The same block for the plain text part: links written out, no other marks.
fn plain(block: &str) -> String {
    let mut out = String::new();
    let mut rest = block;
    while let Some(at) = rest.find('[') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match link(rest) {
            Some((words, to, after)) => {
                out.push_str(&format!("{words} ({to})"));
                rest = after;
            }
            None => {
                out.push('[');
                rest = &rest[1..];
            }
        }
    }
    (out + rest).replace("## ", "").replace("**", "").replace('`', "")
}

/// A button like the site's: a plate with stepped corners, built from cells so every mail program draws it.
fn plate(words: &str, link: &str) -> String {
    let (plate, edge, shade) = ("#f5dea0", "#1c120a", "#c17530");
    let cell = |bg: &str| {
        let bg = if bg.is_empty() { String::new() } else { format!(" bgcolor=\"{bg}\"") };
        format!("<td width=\"4\" height=\"4\"{bg} style=\"width:4px;height:4px;font-size:0;line-height:0\"></td>")
    };
    let wide = |bg: &str| format!("<td height=\"4\" bgcolor=\"{bg}\" style=\"height:4px;font-size:0;line-height:0\"></td>");
    let side = format!("<td width=\"4\" bgcolor=\"{edge}\" style=\"width:4px;font-size:0;line-height:0\"></td>");
    format!(
        "<table role=\"presentation\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\" style=\"margin:24px 0 0\">\n<tr>{none}{top}{none}</tr>\n<tr>{side}<td align=\"center\" bgcolor=\"{plate}\"><a href=\"{}\" target=\"_blank\" style=\"display:inline-block;font-size:17px;padding:11px 24px 9px;font-family:'Trebuchet MS',Verdana,sans-serif;line-height:1.3;font-weight:bold;color:{edge};text-decoration:none\">{}</a></td>{side}</tr>\n<tr>{dark}{under}{dark}</tr>\n<tr>{none}{top}{none}</tr>\n</table>",
        escape(link),
        escape(words),
        none = cell(""),
        top = wide(edge),
        dark = cell(edge),
        under = wide(shade),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const OFF: &str = "https://questlog.cc/newsletter/unsubscribe#t=KEY";

    #[test]
    fn every_letter_ends_with_the_unsubscribe_link() {
        let link = "https://questlog.cc/newsletter/confirm#t=KEY".to_string();
        for l in [Letter::confirm(link), Letter::welcome(), Letter::version(), Letter::news(), Letter::default()] {
            let m = l.mail("https://questlog.cc", OFF);
            let link = m.html.find(&format!("href=\"{OFF}\"")).unwrap_or_else(|| panic!("{}: no link", l.subject));
            assert!(m.html[link..].contains(">Click to unsubscribe</a>") && !m.html[link..].contains("<img"), "{}", l.subject);
            assert!(m.text.ends_with(&format!("Unsubscribe: {OFF}\n")), "{}", m.text);
            assert!(!m.html.contains("<script") && m.html.len() < 100_000, "Gmail cuts a mail off at 102 KB");
        }
    }

    #[test]
    fn the_letters_that_send_themselves_are_finished_and_the_others_say_what_is_missing() {
        assert_eq!(Letter::confirm("https://questlog.cc/".into()).problem(), None);
        assert_eq!(Letter::welcome().problem(), None);
        for l in [Letter::version(), Letter::news()] {
            assert_eq!(l.problem(), Some("Some parts in {{ }} are still to be filled in."));
        }
        let ok = Letter { subject: "Hi".into(), text: "Hello.".into(), ..Default::default() };
        assert_eq!(ok.problem(), None);
        assert!(Letter { subject: "Hi\r\nBcc: x@example.com".into(), ..ok.clone() }.problem().is_some());
        assert!(Letter { button: "Go".into(), link: "javascript:alert(1)".into(), ..ok.clone() }.problem().is_some());
        assert!(Letter::default().problem().is_some());
    }

    #[test]
    fn marks_become_html_and_everything_else_is_escaped() {
        assert_eq!(inline("a < b & \"c\""), "a &lt; b &amp; &quot;c&quot;");
        assert!(inline("**[x](https://a.b/?c=d&e)**").contains("<a href=\"https://a.b/?c=d&amp;e\""));
        assert_eq!(inline("[x](javascript:alert(1))"), "[x](javascript:alert(1))");
        assert_eq!(inline("2 * 3, `open"), "2 * 3, `open");
        assert!(inline("`<b>`").ends_with(">&lt;b&gt;</code>"));
        assert_eq!(plain("**Look** at [this](https://a.b) `now`"), "Look at this (https://a.b) now");
        let l = Letter { text: "## Head\n\n- one\n- two\n\nLast\nline".into(), title: "<Hi>".into(), ..Default::default() };
        let m = l.mail("https://questlog.cc", OFF);
        assert!(m.html.contains(">Head</h2>") && m.html.matches("bgcolor=\"#f8a03a\"").count() == 2 && m.html.contains("Last<br>\nline"));
        assert!(m.html.contains("alt=\"&lt;Hi&gt;\"") && m.html.contains(".gif?title=%3CHi%3E\""), "{}", m.html);
    }
}
