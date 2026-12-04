//! Key dispatch for [`FilesTuiApp`] — Normal mode delegates to the GitHub
//! view; Help mode is a dismiss-only overlay.

use crossterm::event::KeyCode;
use crossterm::event::KeyEvent;

use super::app::{FilesTuiApp, Mode};

impl FilesTuiApp {
    /// Dispatch a key event based on the current mode.
    pub(crate) fn handle_key(&mut self, key: KeyEvent) {
        match self.mode {
            Mode::Normal => self.normal_key(key),
            Mode::Help => match key.code {
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?') | KeyCode::Enter => {
                    self.mode = Mode::Normal;
                }
                _ => {}
            },
        }
    }

    /// Normal-mode bindings: GitHub view keys + app-level keys.
    fn normal_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('?') => self.mode = Mode::Help,
            KeyCode::Char('c')
                if key
                    .modifiers
                    .contains(crossterm::event::KeyModifiers::CONTROL) =>
            {
                self.should_quit = true;
            }
            _ => self.gh_key(key),
        }
    }
}
