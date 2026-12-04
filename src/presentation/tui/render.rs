//! Render pass — frame layout, chrome (tab bar/header/footer), overlays.

use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Widget};
use ratatui::Frame;
use ratatui_ui::{Footer, HelpModal};

use super::app::{FilesTuiApp, Mode};
use super::meta;

impl FilesTuiApp {
    /// Draw the whole UI into `frame`.
    pub(crate) fn render(&mut self, frame: &mut Frame<'_>) {
        let area = frame.area();
        let show_tabs = self.settings.get("ui.tab_bar", "on") == "on";
        // Footer defaults off — hints live behind `?`.
        let show_footer = self.settings.get("ui.footer", "off") == "on";
        let mut v = Vec::new();
        if show_tabs {
            v.push(Constraint::Length(1)); // tab bar
        }
        v.push(Constraint::Min(0)); // body
        if show_footer {
            v.push(Constraint::Length(1)); // footer hints
        }
        let cols = Layout::default()
            .direction(Direction::Vertical)
            .constraints(v)
            .split(area);

        let mut idx = 0;
        let tabs_area = show_tabs.then(|| {
            let a = cols[idx];
            idx += 1;
            a
        });
        let body = cols[idx];
        idx += 1;
        let footer_area = show_footer.then(|| cols[idx]);

        if let Some(a) = tabs_area {
            self.render_tab_bar(a, frame);
        }
        self.render_gh(body, frame);
        if let Some(a) = footer_area {
            self.render_hint(a, frame);
        }
        self.render_overlays(area, frame);
    }

    /// Single-tab bar — just "GitHub" (hidden when `ui.tab_bar = off`).
    fn render_tab_bar(&self, area: Rect, frame: &mut Frame<'_>) {
        const ICON: &str = "\u{e9f4}"; // Material Icon: github
        let label = format!(" {ICON} GitHub ");
        Paragraph::new(Line::styled(
            label,
            self.theme
                .primary_style()
                .add_modifier(ratatui::style::Modifier::BOLD),
        ))
        .render(area, frame.buffer_mut());
    }

    /// Footer key hints (only when `ui.footer = on`).
    fn render_hint(&self, area: Rect, frame: &mut Frame<'_>) {
        let items: Vec<(&str, &str)> = vec![
            ("1-7", "sub-tabs"),
            ("j/k", "move"),
            ("Enter", "open"),
            ("R", "refresh"),
            ("?", "help"),
            ("q", "quit"),
        ];
        Footer::from_items(&items, &self.theme).render(area, frame.buffer_mut());
    }

    fn render_overlays(&mut self, area: Rect, frame: &mut Frame<'_>) {
        if self.mode == Mode::Help {
            HelpModal::new(&self.theme)
                .sections(meta::help_sections())
                .title("cli-github — keys")
                .render(area, frame.buffer_mut());
        }
        self.toast_manager().render(area, frame.buffer_mut());
    }
}
