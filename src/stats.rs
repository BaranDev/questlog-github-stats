//! Raw GitHub data → the numbers the cards show. Pure functions; fetching lives in github.rs.
use crate::dates::{civil_from_days, day_of, days_from_civil};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct RawUser {
    pub login: String,
    pub followers: u64,
    pub prs: u64,
    pub issues: u64,
    pub repo_count: u64,
    pub repos: Vec<RawRepo>,
    /// The repos pushed to last, newest first.
    pub recent: Vec<Recent>,
    pub years: Vec<RawYear>,
}

#[derive(Clone, Debug, Default)]
pub struct RawRepo {
    pub stars: u64,
    pub languages: Vec<(String, u64)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RawYear {
    pub commits: u64,
    pub reviews: u64,
    pub days: Vec<(i64, u64)>,
}

/// A repo somebody works on.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Recent {
    pub name: String,
    /// Its main language, empty when GitHub names none.
    pub language: String,
    pub pushed_at: u64,
    /// Whole days since the last push, set for the card (widgets::shown) and never saved.
    #[serde(skip)]
    pub days: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserStats {
    pub login: String,
    /// The login with the capitals its owner gave it. Missing in what older versions saved.
    #[serde(default)]
    pub name: String,
    pub level: u32,
    pub xp: f64,
    pub commits: u64,
    pub prs: u64,
    pub repos: u64,
    pub stars: u64,
    pub issues: u64,
    pub reviews: u64,
    pub followers: u64,
    pub contributions: u64,
    pub languages: Vec<(String, f64)>,
    pub current_streak: u32,
    pub best_streak: u32,
    /// (month 1 to 12, contributions) for the twelve months up to this one, oldest first. Empty only in what versions
    /// before 2.2 saved, which know nothing of `recent` either.
    #[serde(default)]
    pub months: Vec<(u32, u64)>,
    /// The most days in a row with a contribution inside each of those months. Empty in what versions before 2.4 saved.
    #[serde(default)]
    pub month_runs: Vec<u32>,
    #[serde(default)]
    pub recent: Vec<Recent>,
    /// Contributions on each of the last 365 days, oldest first, and the day number of the newest. For the film at
    /// /year; no card shows them. Empty in what versions before 2.8 saved.
    #[serde(default)]
    pub year: Vec<u32>,
    #[serde(default)]
    pub year_to: i64,
    /// How often the visitors card was shown and since when, set for the card (server::cards) and never saved.
    #[serde(default, skip_serializing)]
    pub visits: u64,
    #[serde(default, skip_serializing)]
    pub visits_since: u64,
    pub fetched_at: u64,
}

/// Reaching level L+1 takes 25·L·(L+1) contributions, so each level costs 50 more than the one before.
pub fn level(total: u64) -> (u32, f64) {
    let mut lvl: u64 = 0;
    while 25 * (lvl + 1) * (lvl + 2) <= total {
        lvl += 1;
    }
    let xp = (total - 25 * lvl * (lvl + 1)) as f64 / (50 * (lvl + 1)) as f64;
    ((lvl + 1) as u32, (xp * 10000.0).round() / 10000.0)
}

pub fn to_next_level(s: &UserStats) -> u64 {
    let l = s.level as u64;
    (25 * l * (l + 1)).saturating_sub(s.contributions)
}

/// Contributions per day. A day returned by two neighbouring yearly queries counts once.
pub fn by_day(years: &[RawYear]) -> HashMap<i64, u64> {
    years.iter().flat_map(|y| y.days.iter().copied()).collect()
}

/// Today's date where it is still earliest and where it is already latest (UTC-12 and UTC+14). GitHub dates a
/// contribution by the person's own clock, and which one that is isn't public.
pub fn todays(now: u64) -> (i64, i64) {
    (day_of(now.saturating_sub(12 * 3600)), day_of(now + 14 * 3600))
}

/// (current, best). A day without a contribution breaks the current streak only once it is over everywhere;
/// otherwise an evening in America, already tomorrow in UTC, would show a living streak as 0.
pub fn streaks(days: &HashMap<i64, u64>, (earliest, latest): (i64, i64)) -> (u32, u32) {
    let Some((&lo, &hi)) = days.keys().min().zip(days.keys().max()) else { return (0, 0) };
    let has = |d: i64| days.get(&d).is_some_and(|&n| n > 0);
    let (mut best, mut run) = (0u32, 0u32);
    for d in lo..=hi {
        run = if has(d) { run + 1 } else { 0 };
        best = best.max(run);
    }
    let last = (earliest - 1..=latest).rev().find(|&d| has(d));
    let current = last.map_or(0, |last| (lo..=last).rev().take_while(|&d| has(d)).count() as u32);
    (current, best)
}

/// The first day of each of the twelve calendar months up to the one of day `today`, oldest first, and of the next.
fn month_starts(today: i64) -> Vec<i64> {
    let (y, m, _) = civil_from_days(today);
    let now = y * 12 + i64::from(m) - 1; // months since the year 0
    (now - 11..=now + 1).map(|n| days_from_civil(n.div_euclid(12), n.rem_euclid(12) as u32 + 1, 1)).collect()
}

/// Contributions in each of those months.
pub fn months(days: &HashMap<i64, u64>, today: i64) -> Vec<(u32, u64)> {
    let starts = month_starts(today);
    let sum = |w: &[i64]| (civil_from_days(w[0]).1, (w[0]..w[1]).filter_map(|d| days.get(&d)).sum());
    starts.windows(2).map(sum).collect()
}

/// The most days in a row with a contribution inside each of those months.
pub fn month_runs(days: &HashMap<i64, u64>, today: i64) -> Vec<u32> {
    let longest = |w: &[i64]| {
        let (mut best, mut run) = (0, 0);
        for d in w[0]..w[1] {
            run = if days.get(&d).is_some_and(|&n| n > 0) { run + 1 } else { 0 };
            best = best.max(run);
        }
        best
    };
    month_starts(today).windows(2).map(longest).collect()
}

/// How many days the film at /year covers.
pub const YEAR: i64 = 365;

/// Contributions on each of the last 365 days, oldest first, and the newest of them: today, or tomorrow where it has
/// begun and already has a contribution.
pub fn year(days: &HashMap<i64, u64>, now: u64) -> (Vec<u32>, i64) {
    let (_, latest) = todays(now);
    let to = if days.get(&latest).is_some_and(|&n| n > 0) { latest } else { day_of(now) };
    let on = |d: i64| days.get(&d).copied().unwrap_or(0).min(u64::from(u32::MAX)) as u32;
    ((to - YEAR + 1..=to).map(on).collect(), to)
}

/// Top languages by code size across repos, as (name, share of the total). Ties sort by name.
pub fn languages(repos: &[RawRepo], top: usize) -> Vec<(String, f64)> {
    let mut sizes: HashMap<&str, u64> = HashMap::new();
    for r in repos {
        for (name, size) in &r.languages {
            *sizes.entry(name).or_default() += size;
        }
    }
    let total = sizes.values().sum::<u64>().max(1) as f64;
    let mut v: Vec<(&str, u64)> = sizes.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    v.into_iter().take(top).map(|(n, s)| (n.to_string(), (s as f64 / total * 10000.0).round() / 10000.0)).collect()
}

pub fn derive(raw: &RawUser, now: u64) -> UserStats {
    let days = by_day(&raw.years);
    let contributions = days.values().sum();
    let (level, xp) = level(contributions);
    let (current_streak, best_streak) = streaks(&days, todays(now));
    let (year, year_to) = year(&days, now);
    UserStats {
        login: raw.login.to_lowercase(),
        name: raw.login.clone(),
        level,
        xp,
        commits: raw.years.iter().map(|y| y.commits).sum(),
        prs: raw.prs,
        repos: raw.repo_count,
        stars: raw.repos.iter().map(|r| r.stars).sum(),
        issues: raw.issues,
        reviews: raw.years.iter().map(|y| y.reviews).sum(),
        followers: raw.followers,
        contributions,
        languages: languages(&raw.repos, 10),
        current_streak,
        best_streak,
        months: months(&days, day_of(now)),
        month_runs: month_runs(&days, day_of(now)),
        visits: 0,
        visits_since: 0,
        recent: raw.recent.clone(),
        year,
        year_to,
        fetched_at: now,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dates::days_from_civil as day;

    fn year(days: &[((i64, u32, u32), u64)]) -> RawYear {
        RawYear { commits: 0, reviews: 0, days: days.iter().map(|&((y, m, d), n)| (day(y, m, d), n)).collect() }
    }

    /// The same day everywhere on earth.
    fn on(y: i64, m: u32, d: u32) -> (i64, i64) {
        (day(y, m, d), day(y, m, d))
    }

    #[test]
    fn a_streak_lives_until_the_day_is_over_where_the_person_is() {
        let days = by_day(&[year(&[((2026, 1, 20), 1), ((2026, 1, 21), 1)])]);
        let at = |d: u32, hour: u64| streaks(&days, todays(day(2026, 1, d) as u64 * 86400 + hour * 3600)).0;
        assert_eq!(at(23, 1), 2, "the evening of the 22nd in California, nothing yet that day");
        assert_eq!(at(23, 11), 2, "still the 22nd at UTC-12");
        assert_eq!(at(23, 12), 0, "the 22nd is over everywhere");
        let ahead = by_day(&[year(&[((2026, 1, 21), 1), ((2026, 1, 22), 1)])]);
        assert_eq!(streaks(&ahead, todays(day(2026, 1, 21) as u64 * 86400 + 20 * 3600)).0, 2, "the 22nd in Tokyo counts at once");
    }

    #[test]
    fn streaks_follow_python_version() {
        let y = year(&[((2026, 1, 1), 1), ((2026, 1, 2), 2), ((2026, 1, 3), 0), ((2026, 1, 4), 1), ((2026, 1, 5), 3), ((2026, 1, 6), 0)]);
        let dup = year(&[((2026, 1, 5), 3)]); // boundary day returned by two yearly queries
        let days = by_day(&[y, dup]);
        assert_eq!(streaks(&days, on(2026, 1, 6)), (2, 2), "nothing yet today: streak counts from yesterday");
        assert_eq!(streaks(&days, on(2026, 1, 7)), (0, 2), "a full empty day breaks it");
        assert_eq!(days.values().sum::<u64>(), 7, "the duplicated day counts once");
    }

    #[test]
    fn streaks_cross_leap_day_and_new_year() {
        let leap = by_day(&[year(&[((2024, 2, 28), 1), ((2024, 2, 29), 1), ((2024, 3, 1), 1)])]);
        assert_eq!(streaks(&leap, on(2024, 3, 1)), (3, 3));
        let ny = by_day(&[year(&[((2025, 12, 31), 2)]), year(&[((2026, 1, 1), 1)])]);
        assert_eq!(streaks(&ny, on(2026, 1, 1)), (2, 2));
        assert_eq!(streaks(&HashMap::new(), on(2026, 1, 1)), (0, 0));
    }

    #[test]
    fn months_end_with_this_one() {
        let days = by_day(&[
            year(&[((2025, 1, 31), 9), ((2025, 2, 1), 1), ((2025, 12, 31), 4)]),
            year(&[((2026, 1, 1), 2), ((2026, 1, 20), 3), ((2026, 1, 31), 5)]),
        ]);
        let m = months(&days, day(2026, 1, 20));
        assert_eq!(m.iter().map(|&(m, _)| m).collect::<Vec<_>>(), [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 1]);
        assert_eq!((m[0].1, m[1].1, m[10].1, m[11].1), (1, 0, 4, 10), "last January is out, and days ahead of UTC count");
        assert_eq!(months(&HashMap::new(), day(2024, 2, 29)).len(), 12);
    }

    #[test]
    fn a_month_counts_only_its_own_days_in_a_row() {
        let run = |from: i64, n: i64| (from..from + n).map(|d| (d, 1));
        let days: HashMap<i64, u64> = run(day(2025, 12, 28), 7).chain(run(day(2026, 1, 10), 5)).chain([(day(2026, 1, 16), 0), (day(2026, 1, 17), 2)]).collect();
        let runs = month_runs(&days, day(2026, 1, 20));
        assert_eq!(runs.len(), 12);
        assert_eq!(runs[10..], [4, 5], "the run over New Year is four days in December and three in January");
        assert_eq!(runs[..10], [0; 10]);
    }

    #[test]
    fn the_year_is_the_last_365_days() {
        let noon = |y, m, d| day(y, m, d) as u64 * 86400 + 12 * 3600;
        let days = by_day(&[year(&[((2025, 1, 19), 9), ((2025, 1, 21), 1), ((2026, 1, 20), 3), ((2026, 1, 21), 2)])]);
        let (y, to) = super::year(&days, noon(2026, 1, 20));
        assert_eq!((y.len(), to), (365, day(2026, 1, 21)), "the 21st has begun in Tokyo and has a contribution");
        assert_eq!((y[0], y[363], y[364]), (0, 3, 2));
        let (y, to) = super::year(&days, day(2026, 1, 20) as u64 * 86400);
        assert_eq!((to, y[0], y[364]), (day(2026, 1, 20), 1, 3), "it is the 21st nowhere yet");
    }

    #[test]
    fn levels() {
        assert_eq!(level(0), (1, 0.0));
        assert_eq!(level(49), (1, 0.98));
        assert_eq!(level(50), (2, 0.0));
        assert_eq!(level(150), (3, 0.0));
        let at = |contributions| to_next_level(&UserStats { level: level(contributions).0, contributions, ..Default::default() });
        assert_eq!((at(0), at(49), at(50), at(3743)), (50, 1, 100, 157));
    }

    #[test]
    fn language_shares() {
        let repos = [
            RawRepo { stars: 0, languages: vec![("Python".into(), 300), ("HTML".into(), 100)] },
            RawRepo { stars: 0, languages: vec![("Python".into(), 100)] },
        ];
        assert_eq!(languages(&repos, 10), vec![("Python".to_string(), 0.8), ("HTML".to_string(), 0.2)]);
    }

    #[test]
    fn empty_account_still_derives() {
        let s = derive(&RawUser { login: "New-User".into(), ..Default::default() }, 1);
        assert_eq!((s.login.as_str(), s.name.as_str(), s.level, s.xp, s.current_streak, s.best_streak), ("new-user", "New-User", 1, 0.0, 0, 0));
        assert_eq!((s.languages.len(), s.contributions), (0, 0));
    }

    #[test]
    fn derive_sums_lifetime_numbers() {
        let mut y1 = year(&[((2025, 6, 1), 4)]);
        y1.commits = 10;
        y1.reviews = 2;
        let mut y2 = year(&[((2026, 6, 1), 6)]);
        y2.commits = 5;
        let raw = RawUser {
            login: "a".into(), followers: 3, prs: 4, issues: 5, repo_count: 2,
            repos: vec![RawRepo { stars: 7, languages: vec![("Rust".into(), 10)] }, RawRepo { stars: 1, languages: vec![] }],
            years: vec![y1, y2],
            ..Default::default()
        };
        let s = derive(&raw, 99);
        assert_eq!((s.commits, s.reviews, s.contributions, s.stars, s.repos), (15, 2, 10, 8, 2));
        assert_eq!(s.fetched_at, 99);
    }
}
