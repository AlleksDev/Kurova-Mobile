use crate::{entities::*, repositories::Repository};
pub use kurova_catalog_domain::use_cases::{find, movement};
#[derive(Clone, Copy)]
pub struct Log<R>(pub R);
impl<R: Repository> Log<R> {
    pub async fn run(self, book: &Book, action: Action) -> Result<Book> {
        self.0.execute(book.revision, action).await
    }
}
pub fn apply(
    book: &mut Book,
    expected: u64,
    action: Action,
    now: i64,
    id: impl FnOnce() -> String,
) -> Result<()> {
    if matches!(action, Action::Load) {
        return Ok(());
    }
    if expected != book.revision {
        return Err("La sesión cambió. Vuelve a cargarla.");
    }
    let active = book.active().is_some();
    match action {
        Action::Start | Action::Begin(_) if !active => {
            book.live = if let Action::Begin(ref key) = action {
                book.plans
                    .iter()
                    .find(|p| p.id == *key)
                    .ok_or("Rutina no disponible.")?
                    .clone()
            } else {
                Plan::default()
            };
            book.sessions.push(Session {
                id: id(),
                started: now,
                finished: None,
                sets: vec![],
                routine: (!book.live.id.is_empty()).then(|| book.live.title()),
                paused_ms: None,
            });
        }
        Action::Theme(dark) => book.dark = dark,
        Action::Note(name, text) if find("").any(|n| n == name) && text.chars().count() <= 500 => {
            if text.trim().is_empty() {
                book.notes.remove(&name);
            } else {
                book.notes.insert(name, text);
            }
        }
        Action::StartRest(seconds)
            if active && (1..=600).contains(&seconds) && book.rest_end <= now =>
        {
            book.rest_end = now + i64::from(seconds) * 1000;
        }
        Action::SavePlan(mut p) if p.valid() => {
            p.name = p.name.trim().into();
            p.description = p.description.trim().into();
            p.updated_ms = Some(now);
            if p.id.is_empty() {
                p.id = id();
                p.created_ms = Some(now);
                book.plans.push(p)
            } else {
                let i = book
                    .plans
                    .iter()
                    .position(|old| old.id == p.id)
                    .ok_or("Rutina no disponible.")?;
                p.created_ms = book.plans[i].created_ms;
                book.plans[i] = p
            }
        }
        Action::DeletePlan(key) => {
            let i = book
                .plans
                .iter()
                .position(|p| p.id == key)
                .ok_or("Rutina no disponible.")?;
            book.plans.remove(i);
        }
        Action::Live(p) if active && p.valid() && p.id == book.live.id => {
            book.live = p;
        }
        Action::Cancel if active && book.active().unwrap().sets.is_empty() => {
            book.sessions.pop();
            book.live = Plan::default();
            book.pause_ms = 0;
            book.paused = 0;
            book.rest_end = 0;
        }
        Action::Correct(i, row)
            if active && row.grams <= 1000000 && (1..=999).contains(&row.reps) =>
        {
            let r = book
                .sessions
                .last_mut()
                .unwrap()
                .sets
                .get_mut(i)
                .filter(|old| old.exercise == row.exercise)
                .ok_or("Serie no disponible.")?;
            *r = row;
        }
        Action::Remove(i) if active && i < book.active().unwrap().sets.len() => {
            book.sessions.last_mut().unwrap().sets.remove(i);
            book.rest_end = 0;
        }
        Action::Record(t) if active && book.paused == 0 => {
            let mut p = book.live.clone();
            let slot = p
                .items
                .iter_mut()
                .find(|v| v.exercise == t.exercise)
                .ok_or("Ejercicio no disponible.")?;
            *slot = t.clone();
            if !p.valid() {
                return Err("Revisa los objetivos. Máximo 200 series en total.");
            }
            record(book, t.row(), 1, t.rest, now)?;
            book.live = p;
        }
        Action::Complete(name) if active && book.paused == 0 => {
            let t = book
                .live
                .items
                .iter()
                .find(|v| v.exercise == name)
                .ok_or("Ejercicio no disponible.")?;
            let n = usize::from(t.series).saturating_sub(t.count(book.active().unwrap()));
            if n == 0 {
                return Err("Ejercicio ya completado.");
            }
            record(book, t.row(), n, t.rest, now)?;
        }
        Action::Rest(seconds) if seconds <= 600 => {
            book.rest = seconds;
            if book.rest_end > now {
                book.rest_end = if seconds == 0 {
                    0
                } else {
                    now + i64::from(seconds) * 1000
                }
            }
        }
        Action::EditProfile(name, goal)
            if goal <= 7 && name.chars().count() <= 30 && !name.contains(char::is_control) =>
        {
            book.weekly_goal = goal;
            book.alias = name.trim().into()
        }
        Action::Gym(name) if name.chars().count() <= 80 && !name.contains(char::is_control) => {
            book.gym = name.trim().into()
        }
        Action::Auto(enabled) => book.auto = enabled,
        Action::StopRest => book.rest_end = 0,
        Action::Pause if active && book.paused == 0 => book.paused = now,
        Action::Resume if active && book.paused != 0 => {
            book.pause_ms += (now - book.paused).max(0);
            book.paused = 0
        }
        Action::Undo if active => {
            book.sessions
                .last_mut()
                .unwrap()
                .sets
                .pop()
                .ok_or("No hay series para deshacer.")?;
            book.rest_end = 0
        }
        Action::Unit(lb) => book.pounds = lb,
        Action::Add(row) if active && book.paused == 0 => {
            if !(1..=999).contains(&row.reps)
                || row.grams > 1000000
                || !find("").any(|n| n == row.exercise)
            {
                return Err("Revisa el ejercicio, el peso y las repeticiones.");
            }
            record(book, row, 1, book.rest, now)?;
            book.upgrade();
        }
        Action::Finish if active => {
            let s = book.sessions.last_mut().unwrap();
            if s.sets.is_empty() {
                return Err("Guarda una serie antes de finalizar.");
            }
            s.finished = Some(now.max(s.started));
            let paused = book.pause_ms
                + if book.paused > 0 {
                    (now - book.paused).max(0)
                } else {
                    0
                };
            s.paused_ms = Some(paused.min((now - s.started).max(0)));
            book.live = Plan::default();
            book.paused = 0;
            book.pause_ms = 0;
            book.rest_end = 0;
        }
        _ => return Err("Acción no disponible en esta sesión."),
    }
    book.revision += 1;
    Ok(())
}
#[test]
fn stale_and_finish() {
    let mut b = Book::default();
    apply(&mut b, 0, Action::Start, 1, || "one".into()).unwrap();
    assert!(apply(&mut b, 1, Action::Finish, 2, String::new).is_err());
    let add = Action::Add(Set {
        exercise: "Sentadilla".into(),
        grams: 10000,
        reps: 10,
    });
    apply(&mut b, 1, add.clone(), 3, String::new).unwrap();
    assert!(apply(&mut b, 1, add, 3, String::new).is_err());
    apply(&mut b, 2, Action::Finish, 4, String::new).unwrap();
    assert!(b.active().is_none());
    assert_eq!(b.sessions[0].sets.len(), 1)
}

#[test]
fn independent_clocks_and_undo() {
    let mut b = Book::default();
    for (revision, (t, action)) in [
        (1000, Action::Start),
        (1200, Action::Rest(90)),
        (
            2000,
            Action::Add(Set {
                exercise: "Sentadilla".into(),
                grams: 20000,
                reps: 8,
            }),
        ),
        (3000, Action::Pause),
        (9000, Action::Resume),
    ]
    .into_iter()
    .enumerate()
    {
        apply(&mut b, revision as u64, action, t, || "session".into()).unwrap();
    }
    assert_eq!(b.rest_end, 92000);
    assert_eq!(b.pause_ms, 6000);
    apply(&mut b, 5, Action::Undo, 10000, String::new).unwrap();
    assert_eq!(b.rest_end, 0);
    assert!(b.active().unwrap().sets.is_empty());
    assert!(
        apply(
            &mut b,
            6,
            Action::SavePlan(Plan::default()),
            10001,
            String::new
        )
        .is_err()
    );
}
fn record(book: &mut Book, row: Set, n: usize, rest: u16, now: i64) -> Result<()> {
    let session = book.sessions.last_mut().ok_or("Inicia una sesión.")?;
    if session.sets.len() + n > 200 {
        return Err("Máximo 200 series por sesión.");
    }
    session.sets.extend(std::iter::repeat_n(row, n));
    book.rest_end = if rest == 0 {
        0
    } else {
        now + i64::from(rest) * 1000
    };
    Ok(())
}
#[test]
fn routine_snapshot_survives_edit_and_delete() {
    let mut b = Book {
        routine: vec!["Sentadilla".into()],
        ..Default::default()
    };
    b.upgrade();
    let mut p = Plan {
        name: "Torso".into(),
        days: 5,
        items: vec![b.target("Flexiones")],
        ..Default::default()
    };
    p.items[0].rest = 90;
    let run = |a, now| apply(&mut b.clone(), 0, a, now, String::new);
    assert!(run(Action::Begin("missing".into()), 1).is_err());
    for (i, a) in [
        Action::SavePlan(p),
        Action::Begin("new".into()),
        Action::DeletePlan("new".into()),
        Action::Complete("Flexiones".into()),
        Action::Pause,
        Action::Resume,
        Action::Finish,
    ]
    .into_iter()
    .enumerate()
    {
        apply(&mut b, i as u64, a, i as i64 * 1000, || "new".into()).unwrap();
    }
    assert_eq!(b.plans.len(), 1);
    assert_eq!(b.sessions[0].routine.as_deref(), Some("Torso"));
    assert_eq!(b.sessions[0].paused_ms, Some(1000));
    assert_eq!(b.sessions[0].sets.len(), 3);
}

#[test]
fn planned_volume_and_independent_copies() {
    let mut b = Book::default();
    let mut p = Plan {
        items: vec![b.target("Flexiones")],
        ..Default::default()
    };
    assert_eq!(p.weekly_sets(), None);
    p.goal = "n/a".into();
    assert!(!p.valid());
    p.goal = "Fuerza".into();
    p.description = "a".repeat(241);
    assert!(!p.valid());
    p.description.clear();
    p.days = 0b1000001;
    assert_eq!(p.weekly_sets(), Some(6));
    apply(&mut b, 0, Action::SavePlan(p), 123, || "first".into()).unwrap();
    let mut copy = b.plans[0].duplicate();
    assert_eq!(copy.created_ms, None);
    copy.days = 1;
    apply(&mut b, 1, Action::SavePlan(copy), 234, || "second".into()).unwrap();
    let mut edit = b.plans[1].clone();
    edit.created_ms = Some(12);
    apply(&mut b, 2, Action::SavePlan(edit), 345, String::new).unwrap();
    assert_eq!(b.plans[0].weekly_sets(), Some(6));
    assert_eq!(b.plans[1].weekly_sets(), Some(3));
    assert_eq!(b.plans[1].created_ms, Some(234));
    assert_eq!(b.plans[1].updated_ms, Some(345));
}

#[test]
fn profile_goal_is_optional_and_cannot_exceed_a_week() {
    let mut b = Book::default();
    assert_eq!(b.weekly_goal, 0);
    apply(
        &mut b,
        0,
        Action::EditProfile("Alex".into(), 7),
        1,
        String::new,
    )
    .unwrap();
    assert!(
        apply(
            &mut b,
            1,
            Action::EditProfile("Other".into(), 8),
            2,
            String::new
        )
        .is_err()
    );
    assert_eq!(b.alias, "Alex");
    assert_eq!(b.weekly_goal, 7);
    apply(
        &mut b,
        1,
        Action::EditProfile(String::new(), 0),
        3,
        String::new,
    )
    .unwrap();
    assert_eq!(b.weekly_goal, 0);
}
