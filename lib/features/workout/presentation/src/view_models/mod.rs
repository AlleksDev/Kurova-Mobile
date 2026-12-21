use crate::state::Page;
use kurova_workout_domain::{
    entities::{Action, Book, Plan, Target},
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
    pub weeks_ago: RwSignal<u32>,
    pub history_page: RwSignal<usize>,
    pub ready: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    pub syncing: RwSignal<bool>,
    pub error: RwSignal<&'static str>,
    pub message: RwSignal<&'static str>,
    pub draft: RwSignal<Plan>,
    pub plan_parent: RwSignal<Page>,
    pub home_choice: RwSignal<Option<String>>,
    pub origin: RwSignal<Page>,
    pub slot: RwSignal<Option<usize>>,
    pub editing: RwSignal<Option<usize>>,
    pub target: RwSignal<Target>,
    pub series: RwSignal<String>,
    pub rest: RwSignal<String>,
    pub weight: RwSignal<String>,
    pub reps: RwSignal<String>,
    pub search: RwSignal<String>,
    pub note: RwSignal<String>,
    pub config: RwSignal<bool>,
}
impl<R: Repository> Vm<R> {
    pub fn new(r: R) -> Self {
        Self {
            log: Log(r),
            last_save: RwSignal::new(0.),
            invalid: RwSignal::new(""),
            book: RwSignal::new(Book::default()),
            page: RwSignal::new(Page::Home),
            weeks_ago: RwSignal::new(0),
            history_page: RwSignal::new(0),
            ready: RwSignal::new(false),
            busy: RwSignal::new(false),
            syncing: RwSignal::new(false),
            error: RwSignal::new(""),
            message: RwSignal::new(""),
            draft: RwSignal::new(Plan::default()),
            plan_parent: RwSignal::new(Page::Plans),
            home_choice: RwSignal::new(None),
            origin: RwSignal::new(Page::Editor),
            slot: RwSignal::new(None),
            editing: RwSignal::new(None),
            target: RwSignal::new(Book::default().target("Press de banca")),
            series: RwSignal::new("3".into()),
            rest: RwSignal::new("0".into()),
            weight: RwSignal::new(String::new()),
            reps: RwSignal::new(String::new()),
            search: RwSignal::new(String::new()),
            note: RwSignal::new(String::new()),
            config: RwSignal::new(false),
        }
    }
    pub fn go(self, page: Page) {
        if self.busy.get_untracked() {
            return;
        }
        self.invalid.set("");
        self.error.set("");
        self.message.set("");
        self.history_page.set(0);
        self.weeks_ago.set(0);
        if matches!(
            page,
            Page::History | Page::Plans | Page::Session | Page::Profile
        ) {
            self.home_choice.set(None);
        }
        self.page.set(page);
        window().scroll_to_with_x_and_y(0., 0.);
    }

    pub fn plan(self, p: Plan, page: Page) {
        match self.page.get_untracked() {
            Page::Home if page == Page::Preview => self.plan_parent.set(Page::Home),
            Page::Home | Page::Plans | Page::Session => self.plan_parent.set(Page::Plans),
            Page::Preview if p.id.is_empty() => self.plan_parent.set(Page::Plans),
            _ => (),
        }
        self.draft.set(p);
        self.go(page)
    }
    pub fn current(self, origin: Page) -> Plan {
        if origin == Page::Session {
            self.book.with_untracked(|b| b.live.clone())
        } else {
            self.draft.get_untracked()
        }
    }
    pub fn pick(self, origin: Page, i: Option<usize>) {
        self.origin.set(origin);
        self.slot.set(i);
        self.search.set(String::new());
        self.go(Page::Picker)
    }
    pub fn choose(self, name: &str) {
        let from = self.origin.get_untracked();
        let mut p = self.current(from);
        let t = self.book.with_untracked(|b| b.target(name));
        if let Some(i) = self.slot.get_untracked() {
            p.items[i] = t
        } else {
            p.items.push(t)
        }
        if from == Page::Session {
            self.run(Action::Live(p))
        } else {
            self.plan(p, Page::Editor)
        }
    }
    pub fn open(self, origin: Page, i: usize) {
        self.origin.set(origin);
        self.slot.set(Some(i));
        let t = self.current(origin).items[i].clone();
        self.note.set(
            self.book
                .with_untracked(|b| b.notes.get(&t.exercise).cloned().unwrap_or_default()),
        );
        self.config.set(origin != Page::Session);
        self.fill(t, None);
        self.go(Page::Detail)
    }
    pub fn fill(self, t: Target, index: Option<usize>) {
        self.editing.set(index);
        self.weight
            .set(display(t.grams, self.book.with_untracked(|b| b.pounds)));
        self.reps.set(t.reps.to_string());
        self.series.set(t.series.to_string());
        self.rest.set(t.rest.to_string());
        self.target.set(t);
        self.invalid.set("");
        self.error.set("");
    }
    pub fn reset(self) {
        let origin = self.origin.get_untracked();
        if let Some(i) = self.slot.get_untracked()
            && let Some(t) = self.current(origin).items.get(i)
        {
            self.fill(t.clone(), None)
        }
    }
    pub fn edit_row(self, i: usize) {
        let mut t = self.target.get_untracked();
        self.book.with_untracked(|b| {
            let r = &b.active().unwrap().sets[i];
            t.grams = r.grams;
            t.reps = r.reps
        });
        self.fill(t, Some(i));
        window().scroll_to_with_x_and_y(0., 0.);
    }
    pub fn note_changed(self) -> bool {
        self.book.with_untracked(|b| {
            b.notes
                .get(&self.target.get_untracked().exercise)
                .cloned()
                .unwrap_or_default()
        }) != self.note.get_untracked()
    }
    pub fn dirty(self) -> bool {
        let t = self.target.get_untracked();
        self.note_changed()
            || self.weight.get_untracked()
                != display(t.grams, self.book.with_untracked(|b| b.pounds))
            || self.reps.get_untracked() != t.reps.to_string()
            || self.series.get_untracked() != t.series.to_string()
            || self.rest.get_untracked() != t.rest.to_string()
    }
    pub fn fail(self, field: &'static str, message: &'static str) {
        if matches!(field, "rest" | "series") {
            self.config.set(true)
        }
        self.invalid.set(field);
        self.error.set(message);
    }
    pub fn save(self, record: bool) {
        if self.busy.get_untracked()
            || (record
                && self.editing.get_untracked().is_none()
                && js_sys::Date::now() - self.last_save.get_untracked() < 450.)
        {
            return;
        }
        let mut t = self.target.get_untracked();
        t.grams = match grams(
            &self.weight.get_untracked(),
            self.book.with_untracked(|b| b.pounds),
        ) {
            Ok(v) => v,
            Err(e) => return self.fail("weight", e),
        };
        let Ok(n @ 1..=999) = self.reps.get_untracked().parse() else {
            return self.fail("reps", "Escribe de 1 a 999 repeticiones.");
        };
        t.reps = n;
        if let Some(i) = self.editing.get_untracked() {
            self.run(Action::Correct(i, t.row()));
            return;
        }
        let Ok(n @ 1..=50) = self.series.get_untracked().parse() else {
            return self.fail("series", "Elige entre 1 y 50 series.");
        };
        t.series = n;
        let Ok(n @ 0..=600) = self.rest.get_untracked().parse() else {
            return self.fail("rest", "El descanso debe ser de 0 a 600 segundos.");
        };
        t.rest = n;
        let origin = self.origin.get_untracked();
        let mut plan = self.current(origin);
        let i = self.slot.get_untracked().unwrap();
        plan.items[i] = t.clone();
        if !plan.valid() {
            return self.fail(
                "series",
                "Revisa la rutina. El máximo son 200 series en total.",
            );
        }
        match origin {
            Page::Session if record => self.run(Action::Record(t)),
            Page::Session => self.run(Action::Live(plan)),
            Page::Preview => self.run(Action::SavePlan(plan)),
            _ => self.plan(plan, Page::Editor),
        }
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
                        Action::Load | Action::Begin(_) | Action::Start => {
                            if self.book.with_untracked(|b| b.active().is_some()) {
                                self.go(Page::Session)
                            }
                        }
                        Action::SavePlan(p) => {
                            let saved = self.book.with_untracked(|b| {
                                if p.id.is_empty() {
                                    b.plans.last().cloned()
                                } else {
                                    b.plans.iter().find(|v| v.id == p.id).cloned()
                                }
                            });
                            if let Some(s) = saved {
                                self.plan(s, Page::Preview)
                            }
                        }
                        Action::DeletePlan(_) => self.go(Page::Plans),
                        Action::Cancel => self.go(Page::Home),
                        Action::Theme(_) | Action::StartRest(_) => {}
                        Action::Note(_, _) => {
                            self.note.set(self.book.with_untracked(|b| {
                                b.notes
                                    .get(&self.target.get_untracked().exercise)
                                    .cloned()
                                    .unwrap_or_default()
                            }));
                            self.message.set("Anotación guardada.")
                        }
                        Action::Live(_) => self.go(Page::Session),
                        Action::Complete(_) => self.message.set("Ejercicio completado."),
                        Action::Correct(..) | Action::Remove(_) => {
                            self.reset();
                            self.message.set("Series actualizadas.")
                        }
                        Action::Record(_) | Action::Add(_) => {
                            self.reset();
                            self.last_save.set(js_sys::Date::now());
                            self.config.set(false);
                            self.message.set("Serie guardada.")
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
                        Action::EditProfile(..) => {
                            self.message.set("Perfil guardado en este dispositivo.")
                        }
                        Action::Gym(_) => self.message.set("Sede guardada en este dispositivo."),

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
