#[cfg(not(target_arch = "wasm32"))]
pub use kurova_places_di::native::nearby;
#[cfg(target_os = "android")]
pub use kurova_workout_di::native::authorize;
#[cfg(not(target_arch = "wasm32"))]
pub use kurova_workout_di::native::journal;
#[cfg(target_arch = "wasm32")]
pub fn mount() {
    kurova_workout_di::web::mount(kurova_places_di::web::picker)
}
