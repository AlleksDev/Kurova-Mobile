use leptos::prelude::*;
pub fn mount(picker: fn(RwSignal<String>) -> AnyView) {
    kurova_workout_presentation::screens::mount(kurova_workout_data::repositories::Client, picker)
}
