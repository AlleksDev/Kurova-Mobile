//! Series for the chart, in chronological order. Sessions are ordered by finish time.
use kurova_workout_domain::entities::Book;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Metric {
    Weight,
    Reps,
    Volume,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Point {
    pub finished: i64,
    pub max_grams: u32,
    pub reps: u32,
    pub volume: u64,
}

impl Point {
    pub fn value(self, metric: Metric, pounds: bool) -> f64 {
        let scale = if pounds { 453.59237 } else { 1000. };
        match metric {
            Metric::Weight => f64::from(self.max_grams) / scale,
            Metric::Reps => f64::from(self.reps),
            Metric::Volume => self.volume as f64 / scale,
        }
    }
}

#[derive(PartialEq, Debug)]
pub struct Trend {
    pub name: String,
    pub points: Vec<Point>,
}
impl Trend {
    pub fn initial(&self) -> Metric {
        if self.points.iter().all(|p| p.max_grams == 0) {
            Metric::Reps
        } else {
            Metric::Weight
        }
    }
}

/// Keep just the latest four observations per movement, even for long histories.
/// A missing observation is different from a set with zero external load.
pub fn trends(book: &Book, before: i64, only: Option<&str>) -> Vec<Trend> {
    let mut out = Vec::<Trend>::new();
    let mut index = std::collections::HashMap::<&str, usize>::new();
    for s in book.sessions.iter().rev() {
        let Some(finished) = s.finished.filter(|&t| t < before) else {
            continue;
        };
        let mut session = std::collections::HashMap::<usize, Point>::new();
        for row in &s.sets {
            if only.is_some_and(|name| name != row.exercise) {
                continue;
            }
            let i = *index.entry(&row.exercise).or_insert_with(|| {
                out.push(Trend {
                    name: row.exercise.clone(),
                    points: Vec::with_capacity(4),
                });
                out.len() - 1
            });
            if out[i].points.len() >= 4 {
                continue;
            }
            let point = session.entry(i).or_default();
            point.finished = finished;
            point.max_grams = point.max_grams.max(row.grams);
            point.reps += u32::from(row.reps);
            point.volume += u64::from(row.reps) * u64::from(row.grams);
        }
        for (i, point) in session {
            out[i].points.push(point)
        }
        if only.is_some() && out.first().is_some_and(|t| t.points.len() == 4) {
            break;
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
        for n in 1..=8 {
            b.sessions.push(Session {
                id: n.to_string(),
                started: 0,
                finished: (n != 8).then_some(n),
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
            [3, 4, 5, 6]
        );
        let p = t[0].points[3];
        assert_eq!(p.value(Metric::Weight, false), 60.);
        assert_eq!(p.value(Metric::Volume, false), 580.);
        assert_eq!(p.value(Metric::Reps, true), 11.);
        assert!((p.value(Metric::Weight, true) - 132.277).abs() < 0.001);
        assert_eq!(t[1].initial(), Metric::Reps);
        assert!(trends(&b, 1, None).is_empty());
        assert_eq!(
            trends(&b, i64::MAX, Some("Flexiones"))[0]
                .points
                .last()
                .unwrap()
                .finished,
            7
        );
    }
}
