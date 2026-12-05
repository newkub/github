//! GitHub use case — wraps the `GithubOps` port.

use std::path::Path;

use serde_json::Value;

use super::ports::GithubOps;
use crate::shared::kernel::Result;

/// GitHub operations facade.
pub struct GithubUseCase<A: GithubOps> {
    adapter: A,
}

impl<A: GithubOps> GithubUseCase<A> {
    /// Wrap an adapter.
    pub fn new(adapter: A) -> Self {
        Self { adapter }
    }

    /// Probe gh/auth/repo for `dir`.
    pub fn probe(&mut self, dir: &Path) {
        self.adapter.probe(dir);
    }

    /// Replace the adapter (background refresh result).
    pub fn replace(&mut self, adapter: A) {
        self.adapter = adapter;
    }

    /// `true` when authenticated.
    pub fn authed(&self) -> bool {
        self.adapter.authed()
    }

    /// Status line.
    pub fn status(&self) -> &str {
        self.adapter.status()
    }

    /// `owner/name` when detected.
    pub fn repo_name(&self) -> Option<String> {
        self.adapter.repo_name()
    }

    /// Rows for sub-tab `tab`.
    pub fn rows(&self, tab: usize, dir: &Path) -> Vec<(u64, String, String, String)> {
        self.adapter.rows(tab, dir)
    }

    /// Open PR/issue in browser.
    pub fn open_web(&self, dir: &Path, kind: &str, number: u64) -> Result<()> {
        self.adapter.open_web(dir, kind, number)
    }

    /// `gh pr list` raw JSON.
    pub fn pr_list(&self, dir: &Path, state: &str, limit: u32) -> Result<Value> {
        self.adapter.pr_list(dir, state, limit)
    }

    /// `gh pr view <n>` raw JSON.
    pub fn pr_view(&self, dir: &Path, number: u64) -> Result<Value> {
        self.adapter.pr_view(dir, number)
    }

    /// `gh issue list` raw JSON.
    pub fn issue_list(&self, dir: &Path, state: &str, limit: u32) -> Result<Value> {
        self.adapter.issue_list(dir, state, limit)
    }

    /// `gh issue view <n>` raw JSON.
    pub fn issue_view(&self, dir: &Path, number: u64) -> Result<Value> {
        self.adapter.issue_view(dir, number)
    }

    /// `gh api notifications` raw JSON.
    pub fn notif_list(&self) -> Result<Value> {
        self.adapter.notif_list()
    }

    /// `gh run list` raw JSON.
    pub fn run_list(&self, dir: &Path, limit: u32) -> Result<Value> {
        self.adapter.run_list(dir, limit)
    }

    /// `gh release list` raw JSON.
    pub fn release_list(&self, dir: &Path, limit: u32) -> Result<Value> {
        self.adapter.release_list(dir, limit)
    }

    /// `gh repo view` raw JSON.
    pub fn repo_view(&self, dir: &Path) -> Result<Value> {
        self.adapter.repo_view(dir)
    }

    /// `gh pr create`.
    pub fn pr_create(
        &self,
        dir: &Path,
        title: &str,
        body: &str,
        draft: bool,
        base: Option<&str>,
    ) -> Result<Value> {
        self.adapter.pr_create(dir, title, body, draft, base)
    }

    /// `gh issue create`.
    pub fn issue_create(&self, dir: &Path, title: &str, body: &str) -> Result<Value> {
        self.adapter.issue_create(dir, title, body)
    }

    /// `gh pr checkout`.
    pub fn pr_checkout(&self, dir: &Path, number: u64) -> Result<Value> {
        self.adapter.pr_checkout(dir, number)
    }

    /// `gh pr diff`.
    pub fn pr_diff(&self, dir: &Path, number: u64, patch: bool) -> Result<Value> {
        self.adapter.pr_diff(dir, number, patch)
    }

    /// `gh pr checks`.
    pub fn pr_checks(&self, dir: &Path, number: u64) -> Result<Value> {
        self.adapter.pr_checks(dir, number)
    }

    /// `gh <kind> comment`.
    pub fn comment(&self, dir: &Path, kind: &str, number: u64, body: &str) -> Result<Value> {
        self.adapter.comment(dir, kind, number, body)
    }

    /// `gh pr review`.
    pub fn review(
        &self,
        dir: &Path,
        number: u64,
        action: &str,
        body: Option<&str>,
    ) -> Result<Value> {
        self.adapter.review(dir, number, action, body)
    }

    /// `gh pr merge`.
    pub fn pr_merge(&self, dir: &Path, number: u64, method: &str) -> Result<Value> {
        self.adapter.pr_merge(dir, number, method)
    }

    /// `gh pr close`.
    pub fn pr_close(&self, dir: &Path, number: u64) -> Result<Value> {
        self.adapter.pr_close(dir, number)
    }

    /// `gh issue close`.
    pub fn issue_close(&self, dir: &Path, number: u64) -> Result<Value> {
        self.adapter.issue_close(dir, number)
    }

    /// `gh search`.
    pub fn search(&self, query: &str, kind: &str, limit: u32) -> Result<Value> {
        self.adapter.search(query, kind, limit)
    }

    /// `gh repo create`.
    pub fn repo_create(&self, name: &str, private: bool) -> Result<Value> {
        self.adapter.repo_create(name, private)
    }

    /// `gh repo clone`.
    pub fn repo_clone(&self, dir: &Path, name: &str) -> Result<Value> {
        self.adapter.repo_clone(dir, name)
    }
}
