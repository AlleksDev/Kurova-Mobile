use tauri::AppHandle;
#[cfg(target_os = "android")]
pub fn key(app: &AppHandle, _: bool) -> Result<String, String> {
    use tauri::Manager;
    #[derive(serde::Deserialize)]
    struct Secret {
        key: String,
    }
    let handle = app.state::<tauri::plugin::PluginHandle<tauri::Wry>>();
    handle
        .run_mobile_plugin::<Secret>("openVault", serde_json::json!({}))
        .map(|s| s.key)
        .map_err(|_| "Keystore no disponible".to_string())
}
#[cfg(any(windows, target_os = "ios", target_os = "macos"))]
pub fn key(_: &AppHandle, exists: bool) -> Result<String, String> {
    let error = "No se pudo desbloquear el perfil.";
    let entry = keyring::Entry::new("mx.kurova.training", "guest-v2").map_err(|_| error)?;
    match entry.get_password() {
        Ok(s) => Ok(s),
        Err(keyring::Error::NoEntry) if !exists => {
            let mut bytes = [0u8; 32];
            getrandom::fill(&mut bytes).map_err(|_| error)?;
            let value: String = bytes.iter().map(|v| format!("{v:02x}")).collect();
            entry.set_password(&value).map_err(|_| error)?;
            Ok(value)
        }
        _ => Err(error.into()),
    }
}
#[cfg(not(any(windows, target_os = "ios", target_os = "macos", target_os = "android")))]
pub fn key(_: &AppHandle, _: bool) -> Result<String, String> {
    Err("Falta el almacén de claves de esta plataforma".into())
}
