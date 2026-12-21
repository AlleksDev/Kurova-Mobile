#[cfg(not(target_arch = "wasm32"))]
pub fn nearby(lat: f64, lon: f64) -> Result<String, String> {
    kurova_places_domain::use_cases::validate(lat, lon)?;
    let base = std::env::var("KUROVA_PLACES")
        .ok()
        .or_else(|| option_env!("KUROVA_PLACES").map(String::from))
        .ok_or("Configura el servicio de lugares")?;
    let err = "No se pudo consultar la zona.";
    let url = reqwest::Url::parse(&base).map_err(|_| err)?;
    if url.scheme() != "https" && !(url.scheme() == "http" && url.host_str() == Some("127.0.0.1")) {
        return Err(err.into());
    }
    let response=reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(6)).redirect(reqwest::redirect::Policy::none()).build().map_err(|_|err)?
 .post(url.join("/v1/places/nearby").map_err(|_|err)?)
 .json(&serde_json::json!({"lat":(lat*100.).round()/100.,"lon":(lon*100.).round()/100.,"radius_m":3000,"kind":"gym"})).send().and_then(|r|r.error_for_status()).and_then(|r|r.json::<serde_json::Value>()).map_err(|_|err)?;
    let items: Vec<_> = response["places"]
        .as_array()
        .ok_or(err)?
        .iter()
        .take(50)
        .filter_map(|p| Some((p["name"].as_str()?, p["distance_m"].as_f64()? as u32)))
        .collect();
    serde_json::to_string(&items).map_err(|_| err.into())
}
