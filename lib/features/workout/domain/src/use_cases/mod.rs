use crate::{entities::*, repositories::Repository};
pub use kurova_catalog_domain::use_cases::find;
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
        Action::Start if !active => book.sessions.push(Session {
            id: id(),
            started: now,
            finished: None,
            sets: vec![],
        }),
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
        Action::Routine(names)
            if names.len() <= 12 && names.iter().all(|name| find("").any(|n| n == name)) =>
        {
            book.routine = names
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
            let session = book.sessions.last_mut().unwrap();
            if session.sets.len() >= 200 {
                return Err("La sesión llegó al límite de 200 series.");
            }
            session.sets.push(row);
            book.rest_end = if book.rest == 0 {
                0
            } else {
                now + i64::from(book.rest) * 1000
            };
        }
        Action::Finish if active => {
            let s = book.sessions.last_mut().unwrap();
            if s.sets.is_empty() {
                return Err("Guarda una serie antes de finalizar.");
            }
            s.finished = Some(now.max(s.started));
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
            Action::Routine(vec!["Desconocido".into()]),
            10001,
            String::new
        )
        .is_err()
    );
}
