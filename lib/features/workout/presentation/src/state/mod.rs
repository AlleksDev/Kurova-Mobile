pub mod activity;
pub mod progress;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Home,
    Session,
    History,
    Profile,
    Settings,
    Plans,
    Editor,
    Preview,
    Picker,
    Detail,
}

/// If two plans have the same date keep their library order. A flexible
/// routine is suggested only when there are no scheduled routines.
pub fn next_day(days: u8, today: usize) -> Option<usize> {
    (0..7).find(|delta| days & (1 << ((today + delta) % 7)) != 0)
}
pub fn suggested_plan(
    plans: &[kurova_workout_domain::entities::Plan],
    today: usize,
) -> Option<usize> {
    plans
        .iter()
        .enumerate()
        .min_by_key(|(_, p)| next_day(p.days, today).unwrap_or(7))
        .map(|(index, _)| index)
}

#[test]
fn suggests_a_day_without_changing_the_training_calendar() {
    use kurova_workout_domain::entities::Plan;
    let plans = [0, 1, 1 << 5, 1].map(|days| Plan {
        days,
        ..Default::default()
    });
    assert_eq!(suggested_plan(&[], 2), None);
    assert_eq!(suggested_plan(&plans[..1], 2), Some(0));
    assert_eq!(suggested_plan(&plans, 0), Some(1));
    assert_eq!(suggested_plan(&plans, 2), Some(2));
    assert_eq!(suggested_plan(&plans, 6), Some(1));
    assert_eq!(next_day(0, 5), None);
    assert_eq!(next_day(0b101, 1), Some(1));
    assert_eq!(next_day(1, 6), Some(1));
}
