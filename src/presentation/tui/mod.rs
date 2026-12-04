//! Presentation submodules — single-view GitHub TUI.

pub mod app;
pub mod app_init;
pub mod github;
pub mod github_render;
pub mod keys;
pub mod meta;
pub mod render;
pub mod run;
pub mod state;
pub mod theme;

pub use run::run;
