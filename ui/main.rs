fn main() {
    #[cfg(target_arch = "wasm32")]
    kurova_core_di::mount()
}
