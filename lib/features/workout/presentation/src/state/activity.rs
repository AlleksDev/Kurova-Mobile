//! Statistics derived entirely from completed sessions. The caller supplies the
//! device's civil day for each timestamp to handle changes in UTC offset.
use kurova_workout_domain::entities::{Book, Session};
use std::collections::BTreeMap;

#[derive(Default, Debug)]
pub struct Day {
    pub sessions: Vec<usize>,
    pub sets: usize,
    pub seconds: i64,
}

#[derive(Default, Debug)]
pub struct Activity {
    pub days: BTreeMap<i64, Day>,
    pub sessions: usize,
    pub sets: usize,
    pub reps: u64,
    pub seconds: i64,
    pub volume: u64,
    pub current: usize,
    pub best: usize,
}

pub fn elapsed(s: &Session) -> i64 {
    (s.finished.unwrap_or(s.started) - s.started - s.paused_ms.unwrap_or(0)).max(0) / 1000
}

impl Activity {
    pub fn from_book(book: &Book, today: i64, day_for: impl Fn(i64) -> i64) -> Self {
        let mut stats = Self::default();
        for (index, s) in book.sessions.iter().enumerate() {
            let Some(finished) = s.finished else { continue };
            let day = day_for(finished);
            if day > today || s.sets.is_empty() {
                continue;
            }
            let record = stats.days.entry(day).or_default();
            record.sessions.push(index);
            record.sets += s.sets.len();
            let seconds = elapsed(s);
            record.seconds += seconds;
            stats.seconds += seconds;
            stats.sessions += 1;
            stats.sets += s.sets.len();
            for set in &s.sets {
                stats.reps += u64::from(set.reps);
                stats.volume += u64::from(set.grams) * u64::from(set.reps);
            }
        }
        let mut last = None;
        let mut run = 0;
        for &day in stats.days.keys() {
            run = if last == Some(day - 1) { run + 1 } else { 1 };
            stats.best = stats.best.max(run);
            last = Some(day);
        }
        // Today's training can still extend a run that ended yesterday.
        if last.is_some_and(|day| day >= today - 1) {
            stats.current = run
        }
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kurova_workout_domain::entities::Set;
    fn session(day: i64) -> Session {
        Session {
            id: day.to_string(),
            started: day * 86400000 - 120000,
            finished: Some(day * 86400000),
            paused_ms: Some(30000),
            routine: None,
            sets: vec![Set {
                exercise: "Remo".into(),
                grams: 40000,
                reps: 10,
            }],
        }
    }
    #[test]
    fn counts_unique_days_and_excludes_pauses_open_and_future_sessions() {
        let mut b = Book::default();
        b.sessions = [1, 2, 3, 7, 7, 8, 13].map(session).to_vec();
        b.sessions.push(Session {
            finished: None,
            ..session(9)
        });
        let day = |ts| ts / 86400000;
        let a = Activity::from_book(&b, 9, day);
        assert_eq!((a.sessions, a.days.len(), a.days[&7].sets), (6, 5, 2));
        assert_eq!((a.current, a.best), (2, 3));
        assert_eq!((a.reps, a.volume, a.seconds), (60, 2400000, 540));
        assert_eq!(Activity::from_book(&b, 8, day).current, 2);
        assert_eq!(Activity::from_book(&b, 10, day).current, 0);
        assert_eq!(Activity::from_book(&Book::default(), 1, day).best, 0);
    }
    #[test]
    fn consecutive_local_days_can_be_shorter_than_24_hours() {
        let mut b = Book::default();
        b.sessions.push(session(1));
        let mut next = session(2);
        next.finished = Some(2 * 86400000 - 3600000);
        b.sessions.push(next);
        let a = Activity::from_book(&b, 2, |time| if time > 86400000 { 2 } else { 1 });
        assert_eq!(a.current, 2);
    }
}
#[cfg(target_arch = "wasm32")]
pub fn local_day(ms: i64) -> i64 {
    let d = js_sys::Date::new(&(ms as f64).into());
    (ms - d.get_timezone_offset() as i64 * 60000).div_euclid(86_400_000)
}

// The Unix epoch was Thursday. Day numbers represent civil dates, not elapsed hours.
pub fn monday(day: i64) -> i64 {
    day - (day + 3).rem_euclid(7)
}

#[cfg(target_arch = "wasm32")]
pub fn local_midnight(day: i64) -> i64 {
    let d = js_sys::Date::new(&((day * 86_400_000) as f64).into());
    js_sys::Date::new_with_year_month_day(
        d.get_utc_full_year(),
        d.get_utc_month() as i32,
        d.get_utc_date() as i32,
    )
    .get_time() as i64
}
