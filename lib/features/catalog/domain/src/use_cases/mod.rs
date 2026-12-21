use crate::entities::{EXERCISES, Movement};

pub fn movement(name: &str) -> Option<&'static Movement> {
    EXERCISES.iter().find(|item| item.name == name)
}

fn normalized(value: &str) -> String {
    value
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' => 'u',
            '-' => ' ',
            other => other,
        })
        .collect()
}

pub fn find(query: &str) -> impl Iterator<Item = &'static str> {
    let q = normalized(query);
    EXERCISES
        .iter()
        .filter(move |item| {
            if q.is_empty() {
                return true;
            }
            let tokens = normalized(&format!(
                "{} {} {} {}",
                item.name, item.aliases, item.group, item.equipment
            ));
            q.split_whitespace().all(|term| tokens.contains(term))
        })
        .map(|item| item.name)
}

#[test]
fn aliases_equipment_and_groups() {
    assert_eq!(find("squat").next(), Some("Sentadilla"));
    assert_eq!(find("  PULL-ups ").next(), Some("Dominadas"));
    assert_eq!(find("maquina piernas").next(), Some("Prensa de piernas"));
    assert_eq!(
        find("mancuerna hombros").next(),
        Some("Elevaciones laterales")
    );
    assert_eq!(find("biceps").next(), Some("Curl de bíceps"));
    assert_eq!(find("sin equipo").count(), 3);
    assert_eq!(find("").count(), 12);
    assert!(movement("personalizado").is_none());
}
