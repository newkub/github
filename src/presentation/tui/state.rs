//! App state enums — mode only (single GitHub view, no tab/pane switching).

/// Modal/input mode the app is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Normal navigation.
    Normal,
    /// `?` — full keybinding help overlay.
    Help,
}
