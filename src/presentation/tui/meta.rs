//! Small display helpers — help sections for the `?` overlay.

use ratatui_ui::HelpSection;

/// Keybinding sections for the quick help modal (`?`).
#[must_use]
pub fn help_sections() -> Vec<HelpSection<'static>> {
    vec![
        HelpSection::new("GitHub")
            .binding(
                "1-7 / p i n a r c v",
                "sub-tabs: prs issues notifs actions releases commits repo",
            )
            .binding("← → / Tab", "cycle sub-tabs")
            .binding("j k / ↑ ↓", "move")
            .binding("g G", "top / bottom")
            .binding("Enter", "open PR/issue in browser")
            .binding("R", "refresh")
            .binding("?", "this help"),
        HelpSection::new("General")
            .binding("q / Ctrl+C", "quit")
            .binding("Esc", "close overlay"),
    ]
}
