//! The `FilesTuiApp` — owns UI state and drives the event loop.
//! Single-purpose: GitHub tab only.

use std::time::Instant;

use ratatui_ui::toast::{Toast, ToastLevel};
use ratatui_ui::{Theme, ToastManager};

use crate::adapters::github::Gh;
use crate::adapters::settings::Settings;
use crate::application::github::GithubUseCase;
use crate::application::settings::SettingsUseCase;

pub use super::github::GhTab;
pub use super::state::Mode;

/// Concrete GitHub use-case type used by the app.
pub type GhUseCase = GithubUseCase<Gh>;

/// Background GitHub refresh payload: probed adapter + rows for a tab index.
type GhRxMsg = (Gh, usize, Vec<super::github::GhRow>);

/// The cli-github application.
pub struct FilesTuiApp {
    /// Repo dir `gh` commands run against (defaults to process cwd).
    pub(crate) dir: std::path::PathBuf,
    pub(crate) gh: GhUseCase,
    pub(crate) gh_probed: bool,
    pub(crate) gh_tab: GhTab,
    pub(crate) gh_rows: Vec<super::github::GhRow>,
    pub(crate) gh_sel: usize,
    /// Panel focus: 0 = sub-tabs, 1 = list.
    pub(crate) gh_focus: usize,
    /// Tab index the in-flight/last background fetch was for.
    pub(crate) gh_fetch_tab: usize,
    pub(crate) gh_rx: Option<std::sync::mpsc::Receiver<GhRxMsg>>,
    pub(crate) settings: SettingsUseCase<Settings>,
    pub(crate) mode: Mode,
    pub(crate) should_quit: bool,
    pub(crate) theme: Theme,
    pub(crate) toasts: Vec<(Toast<'static>, Instant)>,
}

impl FilesTuiApp {
    /// Push a toast that expires after a few seconds.
    pub(crate) fn toast(&mut self, message: impl Into<String>, level: ToastLevel) {
        let msg = message.into();
        self.toasts
            .push((Toast::new(msg, level, &self.theme), Instant::now()));
        if self.toasts.len() > 5 {
            self.toasts.remove(0);
        }
    }

    /// Drop expired toasts + drain the GitHub background channel.
    pub(crate) fn tick(&mut self) {
        self.drain_gh();
        let now = Instant::now();
        self.toasts
            .retain(|(_, at)| now.duration_since(*at) < std::time::Duration::from_secs(4));
    }

    /// Apply a finished background fetch (adapter + rows for its tab).
    pub(crate) fn drain_gh(&mut self) {
        let Some(rx) = &self.gh_rx else { return };
        match rx.try_recv() {
            Ok((gh, tab, rows)) => {
                self.gh.replace(gh);
                self.gh_rx = None;
                self.gh_probed = true;
                if tab == self.gh_fetch_tab {
                    self.gh_rows = rows;
                    if self.gh_sel >= self.gh_rows.len() {
                        self.gh_sel = self.gh_rows.len().saturating_sub(1);
                    }
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.gh_rx = None;
            }
        }
    }

    /// Active toast manager for rendering.
    pub(crate) fn toast_manager(&self) -> ToastManager<'static> {
        let active: Vec<Toast<'static>> = self.toasts.iter().map(|(t, _)| t.clone()).collect();
        ToastManager::new(&self.theme).toasts(active)
    }
}
