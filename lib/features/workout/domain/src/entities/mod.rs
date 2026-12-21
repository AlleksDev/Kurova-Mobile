#[derive(Clone, Debug, PartialEq)]
pub struct Set {
    pub exercise: String,
    pub grams: u32,
    pub reps: u16,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub routine: Option<String>,
    pub paused_ms: Option<i64>,
    pub id: String,
    pub started: i64,
    pub finished: Option<i64>,
    pub sets: Vec<Set>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    pub dark: Option<bool>,
    pub notes: std::collections::BTreeMap<String, String>,
    pub plans: Vec<Plan>,
    pub live: Plan,
    pub login_available: bool,
    pub routine: Vec<String>,
    pub alias: String,
    /// Distinct active days per week. Zero means no target.
    pub weekly_goal: u8,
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
    Theme(Option<bool>),
    Note(String, String),
    StartRest(u16),
    SavePlan(Plan),
    DeletePlan(String),
    Begin(String),
    Live(Plan),
    Record(Target),
    Complete(String),
    Correct(usize, Set),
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
pub type Result<T> = std::result::Result<T, &'static str>;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub id: String,
    pub name: String,
    /// Monday is bit zero. Zero means no fixed schedule.
    pub days: u8,
    /// Empty for an unclassified routine. Never inferred from the exercise names.
    pub goal: String,
    pub description: String,
    pub created_ms: Option<i64>,
    pub updated_ms: Option<i64>,
    pub items: Vec<Target>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub exercise: String,
    pub grams: u32,
    pub reps: u16,
    pub series: u16,
    pub rest: u16,
}
impl Target {
    pub fn row(&self) -> Set {
        Set {
            exercise: self.exercise.clone(),
            grams: self.grams,
            reps: self.reps,
        }
    }
    pub fn count(&self, s: &Session) -> usize {
        s.sets
            .iter()
            .filter(|r| r.exercise == self.exercise)
            .count()
    }
}
impl Book {
    pub fn target(&self, name: &str) -> Target {
        let last = self.previous(name);
        Target {
            exercise: name.into(),
            grams: last.map_or(0, |s| s.grams),
            reps: last.map_or(10, |s| s.reps),
            series: 3,
            rest: self.rest,
        }
    }
    pub fn upgrade(&mut self) {
        if !self.routine.is_empty() && self.plans.is_empty() {
            self.plans.push(Plan {
                id: "legacy".into(),
                items: self.routine.iter().map(|n| self.target(n)).collect(),
                ..Default::default()
            });
        }
        self.routine.clear();
        if let Some(s) = self.active()
            && self.live.items.is_empty()
        {
            let mut items = Vec::<Target>::new();
            for r in &s.sets {
                if !items.iter().any(|t| t.exercise == r.exercise) {
                    items.push(self.target(&r.exercise))
                }
            }
            self.live.items = items;
        }
    }
}
pub const GOALS: [&str; 5] = [
    "Fuerza",
    "Hipertrofia",
    "Resistencia",
    "Acondicionamiento",
    "Fitness general",
];
impl Plan {
    pub fn sets_per_session(&self) -> usize {
        self.items.iter().map(|t| usize::from(t.series)).sum()
    }
    pub fn weekly_sets(&self) -> Option<usize> {
        (self.days != 0).then(|| self.days.count_ones() as usize * self.sets_per_session())
    }
    /// A copy stays in the editor until explicitly saved. Never reuse its source ID.
    pub fn duplicate(&self) -> Self {
        Self {
            name: format!("Copia de {}", self.title())
                .chars()
                .take(60)
                .collect(),
            days: self.days,
            items: self.items.clone(),
            description: self.description.clone(),
            goal: self.goal.clone(),
            ..Default::default()
        }
    }
    pub fn title(&self) -> String {
        if !self.name.is_empty() {
            return self.name.clone();
        }
        if self.id.is_empty() {
            return "Entrenamiento libre".into();
        }
        let first = self.items.first().map_or("Rutina", |t| t.exercise.as_str());
        if self.items.len() > 1 {
            format!("{first} y {} más", self.items.len() - 1)
        } else {
            first.to_owned()
        }
    }
    pub fn valid(&self) -> bool {
        self.days < 128
            && (self.goal.is_empty() || GOALS.contains(&self.goal.as_str()))
            && self.description.chars().count() <= 240
            && !self
                .description
                .chars()
                .any(|c| c.is_control() && c != '\n')
            && self.name.chars().count() <= 60
            && !self.name.contains(char::is_control)
            && !self.items.is_empty()
            && self.items.len() <= 12
            && self.items.iter().enumerate().all(|(i, t)| {
                (1..=50).contains(&t.series)
                    && (1..=999).contains(&t.reps)
                    && t.grams <= 1000000
                    && t.rest <= 600
                    && crate::use_cases::find("").any(|n| n == t.exercise)
                    && !self.items[..i].iter().any(|a| a.exercise == t.exercise)
            })
            && self.sets_per_session() <= 200
    }
}
