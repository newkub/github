//! Shared `gh` CLI invocation helpers — the single place that spawns
//! `gh` processes. Used by every GitHub adapter module.

use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::Duration;

use crate::shared::kernel::{Error, Result};

/// Default `gh` timeout.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// Run `gh <args>` in `dir`, returning the full output on success.
/// Errors carry gh's stderr (or a generic message) on non-zero exit.
pub(crate) fn run_gh(dir: &Path, args: &[&str]) -> Result<Output> {
    run_gh_timeout(dir, args, DEFAULT_TIMEOUT)
}

/// Run `gh <args>` in `dir` with a custom timeout (seconds granularity).
pub(crate) fn run_gh_timeout(dir: &Path, args: &[&str], timeout: Duration) -> Result<Output> {
    let mut child = Command::new("gh")
        .args(args)
        .current_dir(dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::System(format!("gh spawn: {e}")))?;
    let deadline = std::time::Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(80));
            }
            Ok(None) => {
                let _ = child.kill();
                return Err(Error::System("gh timeout".into()));
            }
            Err(e) => return Err(Error::System(e.to_string())),
        }
    }
    let out = child
        .wait_with_output()
        .map_err(|e| Error::System(e.to_string()))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(Error::System(if stderr.is_empty() {
            format!("gh {} failed", args.first().copied().unwrap_or(""))
        } else {
            stderr
        }));
    }
    Ok(out)
}

/// Run `gh <args>` and return trimmed stdout as a `String`.
pub(crate) fn run_gh_text(dir: &Path, args: &[&str]) -> Result<String> {
    let out = run_gh(dir, args)?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Run `gh <args>` (owned strings) — convenience for dynamically built args.
pub(crate) fn run_gh_owned(dir: &Path, args: &[String]) -> Result<Output> {
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    run_gh(dir, &refs)
}
