use kurova_places_domain::use_cases::{Directory, find};
use leptos::prelude::*;
#[derive(Clone, Copy)]
pub(crate) struct Search<D: Directory> {
    source: D,
    pub lat: RwSignal<String>,
    pub lon: RwSignal<String>,
    pub status: RwSignal<&'static str>,
    pub busy: RwSignal<bool>,
    pub rows: RwSignal<Vec<(String, u32)>>,
}
impl<D: Directory> Search<D> {
    pub fn new(source: D) -> Self {
        Self {
            source,
            lat: RwSignal::new(String::new()),
            lon: RwSignal::new(String::new()),
            status: RwSignal::new(""),
            busy: RwSignal::new(false),
            rows: RwSignal::new(vec![]),
        }
    }
    pub fn run(self) {
        if self.busy.get_untracked() {
            return;
        }
        self.rows.set(vec![]);
        let number = |v: String| v.trim().replace(',', ".").parse::<f64>();
        let (Ok(x), Ok(y)) = (
            number(self.lat.get_untracked()),
            number(self.lon.get_untracked()),
        ) else {
            self.status.set("Escribe la latitud y la longitud.");
            return;
        };
        self.busy.set(true);
        self.status.set("Buscando…");
        leptos::task::spawn_local(async move {
            match find(self.source, x, y).await {
                Ok(items) => {
                    self.status.try_set(if items.is_empty() {
                        "Sin gimnasios a menos de 3 km en el catálogo."
                    } else {
                        "Elige la sede y confirma arriba."
                    });
                    self.rows.try_set(items);
                }
                Err(e) => {
                    self.status.try_set(e);
                }
            }
            self.busy.try_set(false);
        })
    }
}
