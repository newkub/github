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

    // ---- write / search ops (all return `{"output": …}` or JSON) ----

    /// `gh pr create --title … --body … [--draft] [--base …]`.
    fn pr_create(
        &self,
        dir: &Path,
        title: &str,
        body: &str,
        draft: bool,
        base: Option<&str>,
    ) -> Result<Value>;
    /// `gh issue create --title … --body …`.
    fn issue_create(&self, dir: &Path, title: &str, body: &str) -> Result<Value>;
    /// `gh pr checkout <n>`.
    fn pr_checkout(&self, dir: &Path, number: u64) -> Result<Value>;
    /// `gh pr diff <n>` (`patch` accepted, output is always a patch).
    fn pr_diff(&self, dir: &Path, number: u64, patch: bool) -> Result<Value>;
    /// `gh pr checks <n>`.
    fn pr_checks(&self, dir: &Path, number: u64) -> Result<Value>;
    /// `gh <kind> comment <n> --body …` (kind = "pr" | "issue").
    fn comment(&self, dir: &Path, kind: &str, number: u64, body: &str) -> Result<Value>;
    /// `gh pr review <n> --<action> [-b …]` (approve|request-changes|comment).
    fn review(
        &self,
        dir: &Path,
        number: u64,
        action: &str,
        body: Option<&str>,
    ) -> Result<Value>;
    /// `gh pr merge <n> --<method>` (squash|merge|rebase).
    fn pr_merge(&self, dir: &Path, number: u64, method: &str) -> Result<Value>;
    /// `gh pr close <n>`.
    fn pr_close(&self, dir: &Path, number: u64) -> Result<Value>;
    /// `gh issue close <n>`.
    fn issue_close(&self, dir: &Path, number: u64) -> Result<Value>;
    /// `gh search <kind> <query> --json …` (prs|issues|code|repos).
    fn search(&self, query: &str, kind: &str, limit: u32) -> Result<Value>;
    /// `gh repo create <name> [--private|--public]`.
    fn repo_create(&self, name: &str, private: bool) -> Result<Value>;
    /// `gh repo clone <name>` into `dir`.
    fn repo_clone(&self, dir: &Path, name: &str) -> Result<Value>;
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
