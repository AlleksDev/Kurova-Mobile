#[derive(Clone, Debug, PartialEq)]
pub struct Set {
    pub exercise: String,
    pub grams: u32,
    pub reps: u16,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub id: String,
    pub started: i64,
    pub finished: Option<i64>,
    pub sets: Vec<Set>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    pub login_available: bool,
    pub routine: Vec<String>,
    pub gym: String,
    pub rest: u16,
    pub rest_end: i64,
    pub paused: i64,
    pub pause_ms: i64,
    pub auto: bool,
    pub revision: u64,
    pub pounds: bool,
    pub sessions: Vec<Session>,
    pub destination: Option<String>,
}
impl Book {
    pub fn active(&self) -> Option<&Session> {
        self.sessions.last().filter(|s| s.finished.is_none())
    }
    pub fn previous(&self, name: &str) -> Option<&Set> {
        self.sessions
            .iter()
            .rev()
            .flat_map(|s| s.sets.iter().rev())
            .find(|s| s.exercise == name)
    }
}
#[derive(Debug, Clone)]
pub enum Action {
    Load,
    Start,
    Unit(bool),
    Add(Set),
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
pub type Result<T> = std::result::Result<T, &'static str>;
