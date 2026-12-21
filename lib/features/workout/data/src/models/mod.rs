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
    Theme(Option<bool>),
    Note(String, String),
    StartRest(u16),
    SavePlan(PlanData),
    DeletePlan(String),
    Begin(String),
    Live(PlanData),
    Record(TargetData),
    Complete(String),
    Correct(usize, Row),
    Remove(usize),
    Cancel,
    EditProfile(String, u8),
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
            Request::Theme(v) => Self::Theme(v),
            Request::Note(k, v) => Self::Note(k, v),
            Request::StartRest(v) => Self::StartRest(v),
            Request::SavePlan(v) => Self::SavePlan(v.into()),
            Request::DeletePlan(v) => Self::DeletePlan(v),
            Request::Begin(v) => Self::Begin(v),
            Request::Live(v) => Self::Live(v.into()),
            Request::Record(v) => Self::Record(v.into()),
            Request::Complete(v) => Self::Complete(v),
            Request::Remove(v) => Self::Remove(v),
            Request::Cancel => Self::Cancel,
            Request::Correct(i, r) => Self::Correct(i, r.into()),
            Request::EditProfile(v, g) => Self::EditProfile(v, g),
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
            Action::Theme(v) => Self::Theme(v),
            Action::Note(k, v) => Self::Note(k, v),
            Action::StartRest(v) => Self::StartRest(v),
            Action::SavePlan(v) => Self::SavePlan(v.into()),
            Action::DeletePlan(v) => Self::DeletePlan(v),
            Action::Begin(v) => Self::Begin(v),
            Action::Live(v) => Self::Live(v.into()),
            Action::Record(v) => Self::Record(v.into()),
            Action::Complete(v) => Self::Complete(v),
            Action::Remove(v) => Self::Remove(v),
            Action::Cancel => Self::Cancel,
            Action::Correct(i, r) => Self::Correct(i, (&r).into()),
            Action::EditProfile(v, g) => Self::EditProfile(v, g),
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routine: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused_ms: Option<i64>,
}
impl From<&Session> for Record {
    fn from(s: &Session) -> Self {
        Self {
            id: s.id.clone(),
            started: s.started,
            finished: s.finished,
            routine: s.routine.clone(),
            paused_ms: s.paused_ms,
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
            routine: s.routine.clone(),
            paused_ms: s.paused_ms,
            sets: s.sets.into_iter().map(Set::from).collect(),
        }
    }
}
#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    #[serde(default)]
    pub plans: Vec<PlanData>,
    #[serde(default)]
    pub live: PlanData,
    #[serde(default)]
    pub dark: Option<bool>,
    #[serde(default)]
    pub notes: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub login_available: bool,
    #[serde(default)]
    pub routine: Vec<String>,
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub weekly_goal: u8,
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
        let mut book = Self {
            plans: s.plans.into_iter().map(Into::into).collect(),
            live: s.live.into(),
            dark: s.dark,
            notes: s.notes,
            login_available: s.login_available,
            routine: s.routine,
            alias: s.alias,
            weekly_goal: s.weekly_goal,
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
        };
        book.upgrade();
        book
    }
}
pub fn encode(b: &Book) -> Result<String> {
    serde_json::to_string(&Snapshot {
        login_available: b.login_available,
        plans: b.plans.iter().cloned().map(Into::into).collect(),
        live: b.live.clone().into(),
        dark: b.dark,
        notes: b.notes.clone(),
        routine: b.routine.clone(),
        alias: b.alias.clone(),
        weekly_goal: b.weekly_goal,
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
#[derive(Serialize, Deserialize, Default)]
pub struct PlanData {
    id: String,
    name: String,
    days: u8,
    #[serde(default)]
    goal: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    created_ms: Option<i64>,
    #[serde(default)]
    updated_ms: Option<i64>,
    items: Vec<TargetData>,
}
#[derive(Serialize, Deserialize)]
pub struct TargetData {
    exercise: String,
    grams: u32,
    reps: u16,
    series: u16,
    rest: u16,
}
impl From<Plan> for PlanData {
    fn from(v: Plan) -> Self {
        Self {
            id: v.id,
            name: v.name,
            days: v.days,
            goal: v.goal,
            description: v.description,
            created_ms: v.created_ms,
            updated_ms: v.updated_ms,
            items: v.items.into_iter().map(Into::into).collect(),
        }
    }
}
impl From<PlanData> for Plan {
    fn from(v: PlanData) -> Self {
        Self {
            id: v.id,
            name: v.name,
            days: v.days,
            goal: v.goal,
            description: v.description,
            created_ms: v.created_ms,
            updated_ms: v.updated_ms,
            items: v.items.into_iter().map(Into::into).collect(),
        }
    }
}
impl From<Target> for TargetData {
    fn from(v: Target) -> Self {
        Self {
            exercise: v.exercise,
            grams: v.grams,
            reps: v.reps,
            series: v.series,
            rest: v.rest,
        }
    }
}
impl From<TargetData> for Target {
    fn from(v: TargetData) -> Self {
        Self {
            exercise: v.exercise,
            grams: v.grams,
            reps: v.reps,
            series: v.series,
            rest: v.rest,
        }
    }
}
