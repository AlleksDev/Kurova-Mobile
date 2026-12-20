#[cfg(target_arch = "wasm32")]
mod client {
    use kurova_places_domain::use_cases::*;
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen(
        inline_js = "export async function searchPlaces(lat,lon){return window.__TAURI__.core.invoke('nearby',{lat,lon})}"
    )]
    extern "C" {
        #[wasm_bindgen(catch,js_name=searchPlaces)]
        async fn search_places(lat: f64, lon: f64) -> Result<JsValue, JsValue>;
    }
    #[derive(Clone, Copy)]
    pub struct Client;
    impl Directory for Client {
        async fn nearby(self, lat: f64, lon: f64) -> Nearby {
            let err = "Lugares no disponible. Puedes escribir la sede manualmente.";
            let raw = search_places(lat, lon).await.map_err(|_| err)?;
            serde_json::from_str(&raw.as_string().ok_or(err)?).map_err(|_| err)
        }
    }
}
#[cfg(target_arch = "wasm32")]
pub use client::Client;
