//! Per-user stats cache: one small JSON file per login under <dir>/users/, mirrored in memory, plus a short
//! memory of logins GitHub doesn't know (so typos don't cost API calls).
use crate::BoxError;
use crate::people::People;
use crate::stats::UserStats;
use crate::visits::Counter;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

pub const FRESH_SECS: u64 = 43200;
pub const UNKNOWN_SECS: u64 = 3600;
pub const EVICT_SECS: u64 = 30 * 86400;

pub struct Store {
    dir: PathBuf,
    mem: Mutex<Mem>,
    pub people: People,
    pub visits: Counter,
}

#[derive(Default)]
struct Mem {
    users: HashMap<String, UserStats>,
    touched: HashMap<String, u64>, // last request time per login, persisted by sweep()
    unknown: HashMap<String, u64>,
}

/// Logins become file names, so only GitHub's login alphabet is allowed.
fn safe(login: &str) -> bool {
    !login.is_empty() && login.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

impl Store {
    pub fn open(dir: impl Into<PathBuf>) -> Result<Store, BoxError> {
        let dir = dir.into();
        std::fs::create_dir_all(dir.join("users"))?;
        let touched = std::fs::read(dir.join("touched.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let users = dir.join("users");
        let saved = || {
            let names = std::fs::read_dir(&users).into_iter().flatten().flatten();
            let paths = names.map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json"));
            paths.filter_map(|p| p.file_stem()?.to_str().map(str::to_string)).collect()
        };
        let people = People::open(&dir, saved, crate::dates::now_secs());
        let visits = Counter::open(&dir);
        Ok(Store { dir, mem: Mutex::new(Mem { touched, ..Default::default() }), people, visits })
    }

    fn path(&self, login: &str) -> PathBuf {
        self.dir.join("users").join(format!("{login}.json"))
    }

    /// The cached stats and whether they are still fresh. Records the request time for eviction. A login not in
    /// memory is read from disk without holding the lock, so one slow read never stalls every other card.
    pub fn get(&self, login: &str, now: u64) -> Option<(UserStats, bool)> {
        if !safe(login) {
            return None;
        }
        let cached = {
            let mut m = self.mem.lock().unwrap();
            let s = m.users.get(login).cloned();
            if s.is_some() {
                m.touched.insert(login.to_string(), now);
            }
            s
        };
        let s = match cached {
            Some(s) => s,
            None => {
                let s: UserStats = serde_json::from_slice(&std::fs::read(self.path(login)).ok()?).ok()?;
                let mut m = self.mem.lock().unwrap();
                m.touched.insert(login.to_string(), now);
                m.users.entry(login.to_string()).or_insert(s).clone() // a put() meanwhile wins
            }
        };
        let fresh = now.saturating_sub(s.fetched_at) <= FRESH_SECS;
        Some((s, fresh))
    }

    /// A user's saved stats for the admin page, without counting as a request.
    pub fn saved(&self, login: &str) -> Option<UserStats> {
        if !safe(login) {
            return None;
        }
        if let Some(s) = self.mem.lock().unwrap().users.get(login) {
            return Some(s.clone());
        }
        serde_json::from_slice(&std::fs::read(self.path(login)).ok()?).ok()
    }

    pub fn put(&self, stats: UserStats) -> Result<(), BoxError> {
        if !safe(&stats.login) {
            return Err(format!("unsafe login {:?}", stats.login).into());
        }
        if self.people.is_blocked(&stats.login) {
            return Err(format!("{} was removed at the person's request", stats.login).into());
        }
        let path = self.path(&stats.login);
        let tmp = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec(&stats)?;
        let saved = std::fs::write(&tmp, bytes).and_then(|()| std::fs::rename(&tmp, &path)); // atomic: readers never see half a file
        // kept in memory also when the disk is full, or every look at the card would fetch again
        let mut m = self.mem.lock().unwrap();
        m.unknown.remove(&stats.login);
        m.users.insert(stats.login.clone(), stats);
        Ok(saved?)
    }

    /// Drops a user's file and memory entries, so a deleted or renamed account stops being served.
    pub fn forget(&self, login: &str) {
        if !safe(login) {
            return;
        }
        let mut m = self.mem.lock().unwrap();
        let _ = std::fs::remove_file(self.path(login));
        let _ = std::fs::remove_file(self.dir.join("years").join(format!("{login}.json"))); // the past years github.rs keeps
        m.users.remove(login);
        m.touched.remove(login);
        drop(m);
        self.people.remove(login);
        self.visits.forget(login);
    }

    /// (users in memory, logins remembered as not on GitHub), for the admin page.
    pub fn counts(&self, now: u64) -> (usize, usize) {
        let m = self.mem.lock().unwrap();
        (m.users.len(), m.unknown.values().filter(|&&t| now.saturating_sub(t) < UNKNOWN_SECS).count())
    }

    /// Users saved on disk, for the admin page (lists the folder, so call it off the request threads).
    pub fn saved_count(&self) -> Option<usize> {
        Some(std::fs::read_dir(self.dir.join("users")).ok()?.count())
    }

    pub fn mark_unknown(&self, login: &str, now: u64) {
        self.mem.lock().unwrap().unknown.insert(login.to_string(), now);
    }

    pub fn is_unknown(&self, login: &str, now: u64) -> bool {
        self.mem.lock().unwrap().unknown.get(login).is_some_and(|&t| now.saturating_sub(t) < UNKNOWN_SECS)
    }

    /// Deletes users nobody requested for 30 days (counted from the fetch time if not requested since a restart),
    /// forgets expired unknowns and persists request times; returns how many users were deleted. The disk work
    /// runs outside the lock: with 100,000 users it takes seconds, and every card request needs the lock.
    pub fn sweep(&self, now: u64) -> Result<usize, BoxError> {
        let touched = self.mem.lock().unwrap().touched.clone();
        let mut gone = Vec::new();
        for entry in std::fs::read_dir(self.dir.join("users"))? {
            let path = entry?.path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            let Some(login) = path.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
            let last = match touched.get(&login) {
                Some(&t) => t,
                None => std::fs::read(&path)
                    .ok()
                    .and_then(|b| serde_json::from_slice::<UserStats>(&b).ok())
                    .map_or(0, |s| s.fetched_at),
            };
            if now.saturating_sub(last) > EVICT_SECS {
                gone.push((login, path));
            }
        }
        let mut removed = 0;
        let snapshot = {
            let mut m = self.mem.lock().unwrap();
            for (login, _) in &gone {
                // requested since the copy was taken: keep it
                if m.touched.get(login).is_none_or(|&t| now.saturating_sub(t) > EVICT_SECS) {
                    m.users.remove(login);
                    m.touched.remove(login);
                    removed += 1;
                }
            }
            m.unknown.retain(|_, t| now.saturating_sub(*t) < UNKNOWN_SECS);
            // Bound the memory mirror: disk stays the source of truth and get() reloads lazily.
            let Mem { users, touched, .. } = &mut *m;
            users.retain(|login, _| touched.get(login).is_some_and(|&t| now.saturating_sub(t) <= FRESH_SECS));
            serde_json::to_vec(&m.touched)?
        };
        let keep = self.mem.lock().unwrap().touched.clone();
        for (login, path) in gone {
            if !keep.contains_key(&login) {
                std::fs::remove_file(&path)?;
                let _ = std::fs::remove_file(self.dir.join("years").join(format!("{login}.json"))); // the past years github.rs keeps
            }
        }
        std::fs::write(self.dir.join("touched.json"), snapshot)?;
        Ok(removed)
    }
}

/// A folder for one test. It is removed when the test's thread ends, also after a panic. A killed run
/// can't do that, so the first call of every run removes folders older than an hour.
#[cfg(test)]
pub fn temp_dir(name: &str) -> PathBuf {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    struct Made(std::cell::RefCell<Vec<PathBuf>>);
    impl Drop for Made {
        fn drop(&mut self) {
            for dir in self.0.borrow().iter() {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
    }
    thread_local!(static MADE: Made = const { Made(std::cell::RefCell::new(Vec::new())) });
    static SWEEP: std::sync::Once = std::sync::Once::new();
    SWEEP.call_once(|| {
        for e in std::fs::read_dir(std::env::temp_dir()).into_iter().flatten().flatten() {
            let old = || e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|d| d > Duration::from_secs(3600)));
            if e.file_name().to_string_lossy().starts_with("questlog-test-") && old() {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    });
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("questlog-test-{name}-{}-{nanos}", std::process::id()));
    MADE.with(|m| m.0.borrow_mut().push(dir.clone()));
    dir
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stats::{RawUser, derive};

    fn stats(login: &str, fetched_at: u64) -> UserStats {
        derive(&RawUser { login: login.into(), ..Default::default() }, fetched_at)
    }

    #[test]
    fn a_failed_test_leaves_no_folder() {
        let (tx, rx) = std::sync::mpsc::channel();
        let failed = std::thread::spawn(move || {
            let dir = temp_dir("store-panic");
            std::fs::create_dir_all(dir.join("users")).unwrap();
            tx.send(dir).unwrap();
            panic!("on purpose");
        });
        assert!(failed.join().is_err());
        assert!(!rx.recv().unwrap().exists());
    }

    #[test]
    fn a_full_disk_still_shows_the_card() {
        let dir = temp_dir("store-full");
        let s = Store::open(&dir).unwrap();
        std::fs::remove_dir_all(dir.join("users")).unwrap(); // nothing can be written any more
        assert!(s.put(stats("octocat", 1000)).is_err());
        assert!(s.get("octocat", 1000).is_some());
    }

    #[test]
    fn fresh_then_stale_and_persisted() {
        let dir = temp_dir("store-fresh");
        let s = Store::open(&dir).unwrap();
        assert!(s.get("octocat", 1000).is_none());
        s.put(stats("octocat", 1000)).unwrap();
        assert!(s.get("octocat", 1000 + FRESH_SECS).unwrap().1, "12 h old is still fresh");
        assert!(!s.get("octocat", 1001 + FRESH_SECS).unwrap().1);
        let reopened = Store::open(&dir).unwrap();
        assert_eq!(reopened.get("octocat", 1000).unwrap().0.login, "octocat");
    }

    #[test]
    fn unknown_users_are_remembered_for_an_hour() {
        let s = Store::open(temp_dir("store-unknown")).unwrap();
        s.mark_unknown("ghost", 100);
        assert!(s.is_unknown("ghost", 100 + UNKNOWN_SECS - 1));
        assert!(!s.is_unknown("ghost", 100 + UNKNOWN_SECS));
        s.put(stats("ghost", 200)).unwrap();
        assert!(!s.is_unknown("ghost", 201), "a successful fetch clears it");
    }

    #[test]
    fn sweep_evicts_untouched_users() {
        let dir = temp_dir("store-sweep");
        let s = Store::open(&dir).unwrap();
        s.put(stats("old", 0)).unwrap();
        s.put(stats("kept", 0)).unwrap();
        s.get("kept", EVICT_SECS); // requested recently
        assert_eq!(s.sweep(EVICT_SECS + 10).unwrap(), 1);
        assert!(s.get("old", EVICT_SECS + 10).is_none());
        assert!(s.get("kept", EVICT_SECS + 10).is_some());
        assert!(dir.join("touched.json").exists());
    }

    #[test]
    fn sweep_bounds_the_memory_mirror() {
        let s = Store::open(temp_dir("store-mirror")).unwrap();
        s.put(stats("idle", 0)).unwrap();
        s.put(stats("busy", 0)).unwrap();
        s.get("idle", 100);
        s.get("busy", 100 + FRESH_SECS + 5);
        s.sweep(100 + FRESH_SECS + 6).unwrap();
        let m = s.mem.lock().unwrap();
        assert!(!m.users.contains_key("idle"), "untouched for 12 h: dropped from memory");
        assert!(m.users.contains_key("busy"));
        drop(m);
        assert_eq!(s.get("idle", 100 + FRESH_SECS + 7).unwrap().0.login, "idle", "still loads from disk");
    }

    #[test]
    fn forget_removes_file_and_memory() {
        let dir = temp_dir("store-forget");
        let s = Store::open(&dir).unwrap();
        s.put(stats("gone", 0)).unwrap();
        s.get("gone", 1);
        s.forget("gone");
        assert!(s.get("gone", 2).is_none());
        assert!(!dir.join("users").join("gone.json").exists());
        s.forget("../x"); // refused quietly
    }

    #[test]
    fn path_unsafe_logins_are_refused() {
        let s = Store::open(temp_dir("store-safe")).unwrap();
        assert!(s.get("../etc/passwd", 0).is_none());
        assert!(s.put(stats("../x", 0)).is_err());
    }
}
