use crate::entities::*;
pub fn grams(text: &str, pounds: bool) -> Result<u32> {
    let raw = text.trim().replace(',', ".");
    if raw.is_empty()
        || raw.chars().any(|c| !(c.is_ascii_digit() || c == '.'))
        || raw
            .split_once(".")
            .is_some_and(|(_, f)| f.is_empty() || f.len() > 3)
    {
        return Err("Escribe un peso con hasta tres decimales.");
    }
    let value = raw.parse::<f64>().map_err(|_| "Revisa el peso.")?;
    let g = (value * if pounds { 453.59237 } else { 1000. }).round();
    if !(0.0..=1000000.).contains(&g) {
        return Err("Usa un peso entre 0 y 1 000 kg o su equivalente.");
    }
    Ok(g as u32)
}
pub fn display(g: u32, pounds: bool) -> String {
    let v = g as f64 / if pounds { 453.59237 } else { 1000. };
    format!("{v:.3}")
        .trim_end_matches('0')
        .trim_end_matches(".")
        .to_owned()
}
#[test]
fn conversion() {
    assert_eq!(grams("72,5", false), Ok(72500));
    assert_eq!(grams("100", true), Ok(45359));
    for g in [0, 1, 12345, 72500, 1000000] {
        assert_eq!(grams(&display(g, true), true), Ok(g))
    }
    for s in ["", "-1", "NaN", "1e2", "0.0001"] {
        assert!(grams(s, false).is_err())
    }
}
