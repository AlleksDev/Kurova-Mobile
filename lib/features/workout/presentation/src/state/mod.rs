pub mod activity;
pub mod progress;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Home,
    Session,
    History,
    Settings,
    Plans,
    Editor,
    Preview,
    Picker,
    Detail,
}
