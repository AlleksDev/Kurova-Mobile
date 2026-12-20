//! Exercise observations, ordered like the finished sessions in the local book.
use kurova_workout_domain::entities::Book;
use std::collections::HashMap;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Point {
    pub finished: i64,
    pub max_grams: u32,
    pub reps: u32,
    pub sets: u32,
    pub volume: u64,
}

impl Point {
    pub fn load(self, pounds: bool) -> (f64, f64) {
        let scale = if pounds { 453.59237 } else { 1000. };
        (
            f64::from(self.max_grams) / scale,
            self.volume as f64 / scale,
        )
    }
    fn values(self) -> [u32; 3] {
        [self.max_grams, self.reps, self.sets]
    }
}

/// A percentage of each metric's own peak keeps sets and weights comparable.
/// A bodyweight-only exercise stays at zero on the load trace.
pub fn relative(points: &[Point]) -> Vec<[f64; 3]> {
    let mut peaks = [1; 3];
    for p in points {
        let values = p.values();
        for (i, peak) in peaks.iter_mut().enumerate() {
            *peak = (*peak).max(values[i]);
        }
    }
    points
        .iter()
        .map(|p| {
            let values = p.values();
            std::array::from_fn(|i| 100. * f64::from(values[i]) / f64::from(peaks[i]))
        })
        .collect()
}

#[derive(PartialEq, Debug)]
pub struct Trend {
    pub name: String,
    pub points: Vec<Point>,
}

/// Combine sets within a session, preserving separate sessions on the same date.
/// Do not fill rest days or unfinished sessions with invented zeros.
pub fn trends(book: &Book, before: i64, only: Option<&str>) -> Vec<Trend> {
    let mut out = Vec::<Trend>::new();
    let mut index = HashMap::<&str, (usize, usize)>::new();
    for (session, s) in book.sessions.iter().enumerate().rev() {
        let Some(finished) = s.finished.filter(|&t| t < before) else {
            continue;
        };
        for row in &s.sets {
            if only.is_some_and(|name| name != row.exercise) {
                continue;
            }
            let (i, last) = index.entry(&row.exercise).or_insert_with(|| {
                let i = out.len();
                out.push(Trend {
                    name: row.exercise.clone(),
                    points: Vec::new(),
                });
                (i, usize::MAX)
            });
            let points = &mut out[*i].points;
            if *last != session {
                points.push(Point {
                    finished,
                    ..Point::default()
                });
                *last = session;
            }
            let point = points.last_mut().expect("session initialized above");
            point.max_grams = point.max_grams.max(row.grams);
            point.reps += u32::from(row.reps);
            point.sets += 1;
            point.volume += u64::from(row.reps) * u64::from(row.grams);
        }
    }
    for t in &mut out {
        t.points.reverse()
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use kurova_workout_domain::entities::{Session, Set};
    #[test]
    fn groups_by_session_respects_cutoff_and_units() {
        let mut b = Book::default();
        for n in 1..=48 {
            b.sessions.push(Session {
                id: n.to_string(),
                started: 0,
                finished: (n != 48).then_some(n),
                routine: None,
                paused_ms: None,
                sets: vec![
                    Set {
                        exercise: "Press".into(),
                        grams: 50000,
                        reps: 8,
                    },
                    Set {
                        exercise: "Flexiones".into(),
                        grams: 0,
                        reps: 11,
                    },
                    Set {
                        exercise: "Press".into(),
                        grams: 60000,
                        reps: 3,
                    },
                ],
            });
        }
        let t = trends(&b, 7, None);
        assert_eq!(t.len(), 2);
        assert_eq!(
            t[0].points.iter().map(|p| p.finished).collect::<Vec<_>>(),
            [1, 2, 3, 4, 5, 6]
        );
        let p = t[0].points[3];
        assert_eq!(p.load(false), (60., 580.));
        assert_eq!((p.reps, p.sets), (11, 2));
        assert!((p.load(true).0 - 132.277).abs() < 0.001);
        assert_eq!(relative(&t[1].points)[0], [0., 100., 100.]);
        assert_eq!(trends(&b, i64::MAX, None)[0].points.len(), 47);
        assert!(trends(&b, 1, None).is_empty());
        assert_eq!(
            trends(&b, i64::MAX, Some("Flexiones"))[0]
                .points
                .last()
                .unwrap()
                .finished,
            47
        );
    }

    #[test]
    fn shared_axis_preserves_each_metrics_own_scale() {
        let data = [
            Point {
                max_grams: 10000,
                sets: 4,
                reps: 8,
                ..Point::default()
            },
            Point {
                max_grams: 20000,
                sets: 1,
                reps: 16,
                ..Point::default()
            },
        ];
        assert_eq!(relative(&data), [[50., 50., 100.], [100., 100., 25.]]);
        assert!(relative(&[]).is_empty());
    }
}
