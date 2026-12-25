//! How often each login's visitors card was shown: one number and the day it began, no visitor and no address. Kept in
//! memory and written to visitors.json by the hourly sweep and at shutdown, so a crash can cost up to an hour of counts.
use crate::BoxError;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// A card nobody looked at for this long is forgotten.
const KEEP_SECS: u64 = 365 * 86400;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Visits {
    pub n: u64,
    pub since: u64,
    last: u64,
}

pub struct Counter {
    path: PathBuf,
    all: Mutex<HashMap<String, Visits>>,
}

impl Counter {
    /// An unreadable file is kept aside as visitors.json.bad rather than overwritten.
    pub fn open(dir: &Path) -> Counter {
        let path = dir.join("visitors.json");
        let all = std::fs::read(&path).ok().and_then(|b| {
            serde_json::from_slice(&b)
                .inspect_err(|e| {
                    crate::error!("visits", "could not read {}: {e}; kept it as visitors.json.bad and started over", path.display());
                    let _ = std::fs::rename(&path, path.with_extension("json.bad"));
                })
                .ok()
        });
        Counter { path, all: Mutex::new(all.unwrap_or_default()) }
    }

    /// One more visit; returns the count with it.
    pub fn count(&self, login: &str, now: u64) -> Visits {
        let mut all = self.all.lock().unwrap();
        let v = all.entry(login.to_string()).or_insert(Visits { n: 0, since: now, last: now });
        (v.n, v.last) = (v.n + 1, now);
        *v
    }

    pub fn get(&self, login: &str) -> Visits {
        self.all.lock().unwrap().get(login).copied().unwrap_or_default()
    }

    pub fn forget(&self, login: &str) {
        self.all.lock().unwrap().remove(login);
    }

    pub fn sweep(&self, now: u64) {
        self.all.lock().unwrap().retain(|_, v| now.saturating_sub(v.last) <= KEEP_SECS);
    }

    pub fn save(&self) -> Result<(), BoxError> {
        let bytes = serde_json::to_vec(&*self.all.lock().unwrap())?;
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, bytes)?;
        std::fs::rename(&tmp, &self.path)?; // atomic: a crash mid-write never leaves half a file
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::temp_dir;

    #[test]
    fn counts_go_up_survive_a_restart_and_end_with_the_card() {
        let dir = temp_dir("visits");
        std::fs::create_dir_all(&dir).unwrap();
        let c = Counter::open(&dir);
        assert_eq!(c.get("ana").n, 0);
        assert_eq!([c.count("ana", 100).n, c.count("ana", 200).n, c.count("bob", 200).n], [1, 2, 1]);
        c.save().unwrap();
        let c = Counter::open(&dir);
        assert_eq!((c.count("ana", 300).n, c.get("ana").since), (3, 100));
        c.sweep(200 + KEEP_SECS + 1);
        assert_eq!((c.get("ana").n, c.get("bob").n), (3, 0), "a year without a visit");
        c.forget("ana");
        assert_eq!(c.get("ana"), Visits::default());
        std::fs::write(dir.join("visitors.json"), "nonsense").unwrap();
        assert_eq!(Counter::open(&dir).get("ana").n, 0);
        assert!(dir.join("visitors.json.bad").exists());
    }
}
