use crate::state::Page;
use kurova_workout_domain::{
    entities::{Action, Book, Set as WorkoutSet},
    repositories::Repository,
    services::*,
    use_cases::Log,
};
use leptos::prelude::*;
#[derive(Clone, Copy)]
pub struct Vm<R: Repository> {
    pub log: Log<R>,
    last_save: RwSignal<f64>,
    pub invalid: RwSignal<&'static str>,
    pub book: RwSignal<Book>,
    pub page: RwSignal<Page>,
    pub ready: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    pub syncing: RwSignal<bool>,
    pub error: RwSignal<&'static str>,
    pub message: RwSignal<&'static str>,
    pub exercise: RwSignal<String>,
    pub weight: RwSignal<String>,
    pub reps: RwSignal<String>,
    pub search: RwSignal<String>,
}
impl<R: Repository> Vm<R> {
    pub fn new(r: R) -> Self {
        Self {
            log: Log(r),
            last_save: RwSignal::new(0.),
            invalid: RwSignal::new(""),
            book: RwSignal::new(Book::default()),
            page: RwSignal::new(Page::Home),
            ready: RwSignal::new(false),
            busy: RwSignal::new(false),
            syncing: RwSignal::new(false),
            error: RwSignal::new(""),
            message: RwSignal::new(""),
            exercise: RwSignal::new("Press de banca".into()),
            weight: RwSignal::new(String::new()),
            reps: RwSignal::new(String::new()),
            search: RwSignal::new(String::new()),
        }
    }
    pub fn go(self, page: Page) {
        if self.busy.get_untracked() {
            return;
        }
        self.invalid.set("");
        self.error.set("");
        self.message.set("");
        self.page.set(page);
        window().scroll_to_with_x_and_y(0., 0.);
    }
    pub fn select(self, name: String) {
        self.book.with_untracked(|b| {
            let last = b.previous(&name);
            self.weight
                .set(last.map(|s| display(s.grams, b.pounds)).unwrap_or_default());
            self.reps
                .set(last.map(|s| s.reps.to_string()).unwrap_or_default());
        });
        self.exercise.set(name);
        self.invalid.set("");
        self.error.set("");
        self.message.set("");
        self.search.set(String::new())
    }
    pub fn save(self) {
        if self.busy.get_untracked() || js_sys::Date::now() - self.last_save.get_untracked() < 450.
        {
            return;
        }
        self.message.set("");
        let grams = match grams(
            &self.weight.get_untracked(),
            self.book.with_untracked(|b| b.pounds),
        ) {
            Ok(g) => g,
            Err(e) => {
                self.invalid.set("weight");
                self.error.set(e);
                return;
            }
        };
        let Ok(reps @ 1..=999) = self.reps.get_untracked().parse::<u16>() else {
            self.invalid.set("reps");
            self.error.set("Escribe de 1 a 999 repeticiones enteras.");
            return;
        };
        self.run(Action::Add(WorkoutSet {
            exercise: self.exercise.get_untracked(),
            grams,
            reps,
        }))
    }
    pub fn sync_idle(self) {
        if !self.busy.get_untracked()
            && self.ready.get_untracked()
            && self
                .book
                .with_untracked(|b| b.auto && b.destination.is_some() && b.active().is_none())
            && self.page.get_untracked() == Page::Home
        {
            self.synchronize()
        }
    }
    fn synchronize(self) {
        if self.syncing.get_untracked() {
            return;
        }
        self.syncing.set(true);
        let before = self.book.get_untracked();
        leptos::task::spawn_local(async move {
            let result = self.log.run(&before, Action::Backup).await;
            self.syncing.set(false);
            match result {
                Ok(book) => {
                    if !self.busy.get_untracked()
                        && self.book.with_untracked(|b| b.revision) == before.revision
                        && book.revision != before.revision
                    {
                        self.book.set(book);
                    }
                    self.message.set("Sincronización completada.");
                }
                Err(_) => self
                    .message
                    .set("Sincronización pendiente. Reintenta en Ajustes."),
            }
        });
    }
    pub fn run(self, action: Action) {
        if matches!(action, Action::Backup) {
            self.synchronize();
            return;
        }
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.invalid.set("");
        self.error.set("");
        self.message.set("");
        leptos::task::spawn_local(async move {
            let old = self.book.get_untracked();
            let result = self.log.run(&old, action.clone()).await;
            self.busy.set(false);
            match result {
                Err(e) => self.error.set(e),
                Ok(book) => {
                    self.book.set(book);
                    self.ready.set(true);
                    match action {
                        Action::Load | Action::Start => {
                            let active = self.book.with_untracked(|b| b.active().is_some());
                            if active {
                                let name = self.book.with_untracked(|b| {
                                    b.active()
                                        .and_then(|s| s.sets.last())
                                        .map(|s| s.exercise.clone())
                                        .or_else(|| b.routine.first().cloned())
                                        .unwrap_or_else(|| self.exercise.get_untracked())
                                });
                                self.select(name);
                                self.go(Page::Session)
                            }
                        }
                        Action::Add(_) => {
                            self.last_save.set(js_sys::Date::now());
                            self.message.set("Serie guardada en este dispositivo.")
                        }
                        Action::Finish => {
                            self.go(Page::History);
                            self.message.set("Entrenamiento finalizado.");
                            if self
                                .book
                                .with_untracked(|b| b.auto && b.destination.is_some())
                            {
                                self.run(Action::Backup)
                            }
                        }
                        Action::Unit(lb) => {
                            if let Ok(g) = grams(&self.weight.get_untracked(), old.pounds) {
                                self.weight.set(display(g, lb))
                            } else {
                                self.weight.set(String::new())
                            }
                            self.message.set("Unidad actualizada.")
                        }
                        Action::SignIn => self
                            .message
                            .set("Acceso autorizado. Elige si quieres sincronizar."),
                        Action::SignOut => self.message.set("Sesión de cuenta cerrada."),
                        Action::Gym(_) => self.message.set("Sede guardada en este dispositivo."),
                        Action::Routine(_) => self.message.set("Rutina guardada."),
                        Action::Undo => self.message.set("Se quitó la última serie."),
                        Action::Pause | Action::Resume | Action::StopRest | Action::Rest(_) => {}
                        Action::Auto(true) => self.synchronize(),
                        Action::Auto(false) => {}
                        Action::Backup => self.message.set("Sincronización completada."),
                    }
                }
            }
        })
    }
}
