//! Central data location — single source for the `cli-github` state dir.
//!
//! Resolution order:
//! 1. `paths::set_data_dir()` (the `--data-dir` CLI flag),
//! 2. `CLI_GITHUB_HOME` env var,
//! 3. `~/cli-github` (`$HOME`, falling back to `%USERPROFILE%` on Windows).

use std::path::PathBuf;
use std::sync::OnceLock;

static OVERRIDE: OnceLock<PathBuf> = OnceLock::new();

/// Set the data dir once at startup (from `--data-dir`). First call wins.
pub fn set_data_dir(dir: PathBuf) {
    let _ = OVERRIDE.set(dir);
}

/// Resolve the data dir (see module docs for precedence).
#[must_use]
pub fn data_dir() -> PathBuf {
    if let Some(d) = OVERRIDE.get() {
        return d.clone();
    }
    if let Ok(d) = std::env::var("CLI_GITHUB_HOME") {
        if !d.trim().is_empty() {
            return PathBuf::from(d);
        }
    }
    home_dir().join("cli-github")
}

/// `$HOME` on unix, `%USERPROFILE%` (then `%HOME%`) on Windows, `.` fallback.
fn home_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(h) = std::env::var_os("USERPROFILE") {
            return PathBuf::from(h);
        }
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
