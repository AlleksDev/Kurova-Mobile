pub type Nearby = Result<Vec<(String, u32)>, &'static str>;
pub trait Directory: Copy + Send + Sync + 'static {
    fn nearby(self, lat: f64, lon: f64) -> impl std::future::Future<Output = Nearby>;
}
pub fn validate(lat: f64, lon: f64) -> Result<(), &'static str> {
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return Err("Revisa las coordenadas de la zona.");
    }
    Ok(())
}
pub async fn find(source: impl Directory, lat: f64, lon: f64) -> Nearby {
    validate(lat, lon)?;
    source.nearby(lat, lon).await
}
