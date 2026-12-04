//! FilesTuiApp constructor.

use std::path::PathBuf;

use super::app::{FilesTuiApp, GhUseCase, Mode};
use super::github::GhTab;
use super::theme::github_dark_dimmed;

use crate::shared::kernel::Result;

impl FilesTuiApp {
    /// Build the app; `start` = repo dir override (defaults to cwd).
    pub fn new(start: Option<PathBuf>) -> Result<Self> {
        let cwd =
            start.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
        let settings = crate::application::settings::SettingsUseCase::new(
            crate::adapters::settings::Settings::load(),
        );
        Ok(Self {
            dir: cwd,
            gh: GhUseCase::new(crate::adapters::github::Gh::default()),
            gh_probed: false,
            gh_tab: GhTab::Prs,
            gh_rows: vec![],
            gh_sel: 0,
            gh_focus: 1,
            gh_fetch_tab: 0,
            gh_rx: None,
            settings,
            mode: Mode::Normal,
            should_quit: false,
            theme: github_dark_dimmed(),
            toasts: vec![],
        })
    }
}
