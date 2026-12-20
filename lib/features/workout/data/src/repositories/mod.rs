use crate::models::*;
use kurova_workout_domain::{entities::*, repositories::Repository, use_cases::apply};
use wasm_bindgen::prelude::*;
#[wasm_bindgen(
    inline_js = "export function nativeShell(){return !!window.__TAURI__} export async function execute(request){return window.__TAURI__.core.invoke('journal',{request})}"
)]
extern "C" {
    #[wasm_bindgen(js_name=nativeShell)]
    fn native_shell() -> bool;
    #[wasm_bindgen(catch)]
    async fn execute(request: String) -> std::result::Result<JsValue, JsValue>;
}
#[derive(Clone, Copy)]
pub struct Client;
const FAILURE: &str = "No se pudo acceder a la bitácora. Intenta de nuevo.";
fn decode(raw: &str) -> Result<Book> {
    serde_json::from_str::<Snapshot>(raw)
        .map(Into::into)
        .map_err(|_| FAILURE)
}
impl Repository for Client {
    async fn execute(self, revision: u64, action: Action) -> Result<Book> {
        if native_shell() {
            let request =
                serde_json::to_string(&(revision, Request::from(action))).map_err(|_| FAILURE)?;
            let raw=execute(request).await.map_err(|_|"Operación fallida. Revisa el almacenamiento o la conexión si estás respaldando.")?;
            return decode(&raw.as_string().ok_or(FAILURE)?);
        }
        // Browser-only preview. Production shells must never fall back to web storage.
        if !cfg!(debug_assertions) {
            return Err("Abre Kurova en la aplicación.");
        }
        let window = web_sys::window().ok_or(FAILURE)?;
        let storage = window.local_storage().ok().flatten().ok_or(FAILURE)?;
        let key = "kurova.preview.v1";
        let mut b = storage
            .get_item(key)
            .map_err(|_| FAILURE)?
            .as_deref()
            .map(decode)
            .transpose()?
            .unwrap_or_default();
        if !matches!(action, Action::Load) {
            let crypto = window.crypto().map_err(|_| FAILURE)?;
            apply(&mut b, revision, action, js_sys::Date::now() as i64, || {
                crypto.random_uuid()
            })?;
            storage.set_item(key, &encode(&b)?).map_err(|_| FAILURE)?;
        }
        Ok(b)
    }
}
