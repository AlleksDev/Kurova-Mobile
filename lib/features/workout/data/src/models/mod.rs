use kurova_workout_domain::entities::*;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
pub struct Row {
    exercise: String,
    grams: u32,
    reps: u16,
}
impl From<&Set> for Row {
    fn from(s: &Set) -> Self {
        Self {
            exercise: s.exercise.clone(),
            grams: s.grams,
            reps: s.reps,
        }
    }
}
impl From<Row> for Set {
    fn from(r: Row) -> Self {
        Self {
            exercise: r.exercise,
            grams: r.grams,
            reps: r.reps,
        }
    }
}
#[derive(Serialize, Deserialize)]
pub enum Request {
    Load,
    Start,
    Unit(bool),
    Add(Row),
    Finish,
    Rest(u16),
    Routine(Vec<String>),
    Gym(String),
    Pause,
    Resume,
    Undo,
    StopRest,
    Auto(bool),
    SignIn,
    SignOut,
    Backup,
}
impl From<Request> for Action {
    fn from(r: Request) -> Self {
        match r {
            Request::Load => Self::Load,
            Request::Start => Self::Start,
            Request::Unit(v) => Self::Unit(v),
            Request::Add(row) => Self::Add(row.into()),
            Request::Finish => Self::Finish,
            Request::Rest(v) => Self::Rest(v),
            Request::Routine(v) => Self::Routine(v),
            Request::Gym(v) => Self::Gym(v),
            Request::Pause => Self::Pause,
            Request::Resume => Self::Resume,
            Request::Undo => Self::Undo,
            Request::StopRest => Self::StopRest,
            Request::Auto(v) => Self::Auto(v),
            Request::SignIn => Self::SignIn,
            Request::SignOut => Self::SignOut,
            Request::Backup => Self::Backup,
        }
    }
}
impl From<Action> for Request {
    fn from(r: Action) -> Self {
        match r {
            Action::Load => Self::Load,
            Action::Start => Self::Start,
            Action::Unit(v) => Self::Unit(v),
            Action::Add(row) => Self::Add((&row).into()),
            Action::Finish => Self::Finish,
            Action::Rest(v) => Self::Rest(v),
            Action::Routine(v) => Self::Routine(v),
            Action::Gym(v) => Self::Gym(v),
            Action::Pause => Self::Pause,
            Action::Resume => Self::Resume,
            Action::Undo => Self::Undo,
            Action::StopRest => Self::StopRest,
            Action::Auto(v) => Self::Auto(v),
            Action::SignIn => Self::SignIn,
            Action::SignOut => Self::SignOut,
            Action::Backup => Self::Backup,
        }
    }
}
#[derive(Serialize, Deserialize)]
pub struct Record {
    pub id: String,
    pub started: i64,
    pub finished: Option<i64>,
    pub sets: Vec<Row>,
}
impl From<&Session> for Record {
    fn from(s: &Session) -> Self {
        Self {
            id: s.id.clone(),
            started: s.started,
            finished: s.finished,
            sets: s.sets.iter().map(Row::from).collect(),
        }
    }
}
impl From<Record> for Session {
    fn from(s: Record) -> Self {
        Self {
            id: s.id,
            started: s.started,
            finished: s.finished,
            sets: s.sets.into_iter().map(Set::from).collect(),
        }
    }
}
#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    #[serde(default)]
    pub login_available: bool,
    #[serde(default)]
    pub routine: Vec<String>,
    #[serde(default)]
    pub gym: String,
    #[serde(default)]
    pub rest: u16,
    #[serde(default)]
    pub rest_end: i64,
    #[serde(default)]
    pub paused: i64,
    #[serde(default)]
    pub pause_ms: i64,
    #[serde(default)]
    pub auto: bool,
    pub revision: u64,
    pub pounds: bool,
    pub sessions: Vec<Record>,
    pub destination: Option<String>,
}
impl From<Snapshot> for Book {
    fn from(s: Snapshot) -> Self {
        Self {
            login_available: s.login_available,
            routine: s.routine,
            gym: s.gym,
            rest: s.rest,
            rest_end: s.rest_end,
            paused: s.paused,
            pause_ms: s.pause_ms,
            auto: s.auto,
            revision: s.revision,
            pounds: s.pounds,
            sessions: s.sessions.into_iter().map(Session::from).collect(),
            destination: s.destination,
        }
    }
}
pub fn encode(b: &Book) -> Result<String> {
    serde_json::to_string(&Snapshot {
        login_available: b.login_available,
        routine: b.routine.clone(),
        gym: b.gym.clone(),
        rest: b.rest,
        rest_end: b.rest_end,
        paused: b.paused,
        pause_ms: b.pause_ms,
        auto: b.auto,
        revision: b.revision,
        pounds: b.pounds,
        sessions: b.sessions.iter().map(Record::from).collect(),
        destination: b.destination.clone(),
    })
    .map_err(|_| "No se pudo preparar la sesión.")
}
