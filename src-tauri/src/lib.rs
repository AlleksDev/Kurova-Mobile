#[cfg(feature = "shell")]
mod vault;
#[cfg(feature = "shell")]
use tauri::Manager;
#[cfg(feature = "shell")]
#[tauri::command]
async fn journal(app: tauri::AppHandle, request: String) -> Result<String, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|_| "Directorio no disponible")?;
    tauri::async_runtime::spawn_blocking(move || {
        std::fs::create_dir_all(&dir).map_err(|_| "Almacenamiento no disponible".to_string())?;
        #[cfg(target_os = "android")]
        {
            let (_, cmd): (u64, serde_json::Value) =
                serde_json::from_str(&request).map_err(|_| "Solicitud inválida")?;
            if cmd == "SignIn" {
                #[derive(serde::Deserialize)]
                struct Login {
                    token: String,
                }
                let auth = app
                    .state::<tauri::plugin::PluginHandle<tauri::Wry>>()
                    .run_mobile_plugin::<Login>("signIn", serde_json::json!({}))
                    .map_err(|_| "Acceso cancelado")?;
                kurova_core_di::authorize(Some(auth.token));
            } else if cmd == "SignOut" {
                kurova_core_di::authorize(None)
            }
        }
        let path = dir.join("guest-v2.sqlite");
        let key = vault::key(&app, path.exists())?;
        kurova_core_di::journal(&path, &key, &request).map_err(String::from)
    })
    .await
    .map_err(|_| "Error local".to_string())?
}
#[cfg(feature = "shell")]
#[tauri::command]
async fn nearby(lat: f64, lon: f64) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || kurova_core_di::nearby(lat, lon))
        .await
        .map_err(|_| "Lugares no disponible".to_string())?
}
#[cfg(feature = "shell")]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "android")]
    let builder = builder.plugin(
        tauri::plugin::Builder::<tauri::Wry>::new("vault")
            .setup(|app, api| {
                app.manage(api.register_android_plugin("mx.kurova.training", "VaultPlugin")?);
                Ok(())
            })
            .build(),
    );
    builder
        .invoke_handler(tauri::generate_handler![journal, nearby])
        .run(tauri::generate_context!())
        .expect("No se pudo iniciar Kurova");
}
