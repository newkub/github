//! Port traits — the boundary between application logic and adapters.

use std::path::Path;

use serde_json::Value;

use crate::shared::kernel::Result;

/// GitHub backend port (`gh` CLI).
pub trait GithubOps {
    /// Probe gh/auth/repo for `dir` (populates `authed`/`status`/`repo`).
    fn probe(&mut self, dir: &Path);
    /// `true` when `gh auth` is valid.
    fn authed(&self) -> bool;
    /// Status line for the info strip.
    fn status(&self) -> &str;
    /// `owner/name` when a repo was detected.
    fn repo_name(&self) -> Option<String>;
    /// Rows for sub-tab `tab` (0=prs,1=issues,2=notifs,3=actions,4=releases,5=commits,6=repo).
    fn rows(&self, tab: usize, dir: &Path) -> Vec<(u64, String, String, String)>;
    /// Open PR/issue `number` of `kind` ("pr"/"issue") in browser.
    fn open_web(&self, dir: &Path, kind: &str, number: u64) -> Result<()>;

    /// `gh pr list` raw JSON.
    fn pr_list(&self, dir: &Path, state: &str, limit: u32) -> Result<Value>;
    /// `gh pr view <n>` raw JSON.
    fn pr_view(&self, dir: &Path, number: u64) -> Result<Value>;
    /// `gh issue list` raw JSON.
    fn issue_list(&self, dir: &Path, state: &str, limit: u32) -> Result<Value>;
    /// `gh issue view <n>` raw JSON.
    fn issue_view(&self, dir: &Path, number: u64) -> Result<Value>;
    /// `gh api notifications` raw JSON.
    fn notif_list(&self) -> Result<Value>;
    /// `gh run list` raw JSON.
    fn run_list(&self, dir: &Path, limit: u32) -> Result<Value>;
    /// `gh release list` raw JSON.
    fn release_list(&self, dir: &Path, limit: u32) -> Result<Value>;
    /// `gh repo view` raw JSON.
    fn repo_view(&self, dir: &Path) -> Result<Value>;
}

/// Settings backend port.
pub trait SettingsOps {
    /// All `(key, label, current)` rows.
    fn rows(&self) -> Vec<(String, String, String)>;
    /// Current value.
    fn get(&self, key: &str, default: &str) -> String;
    /// Persist a value.
    fn set(&mut self, key: &str, value: &str);
}
