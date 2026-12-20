use crate::entities::EXERCISES;
pub fn find(query: &str) -> impl Iterator<Item = &'static str> {
    let q = query.trim().to_lowercase();
    EXERCISES
        .iter()
        .filter(move |(name, alias)| name.to_lowercase().contains(&q) || alias.contains(&q))
        .map(|(name, _)| *name)
}
#[test]
fn aliases() {
    assert_eq!(find("squat").next(), Some("Sentadilla"));
}
