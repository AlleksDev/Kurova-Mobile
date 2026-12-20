use leptos::prelude::*;
pub fn picker(name: RwSignal<String>) -> AnyView {
    kurova_places_presentation::screens::picker(kurova_places_data::repositories::Client, name)
}
