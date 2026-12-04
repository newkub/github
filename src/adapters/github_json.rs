//! GitHub JSON fetchers — `gh … --json` wrappers for the non-interactive
//! CLI. Split from `github_rows.rs`.

use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use crate::shared::kernel::{Error, Result};

use super::github::Gh;

/// Parse `gh` stdout as JSON.
fn json_out(out: std::process::Output) -> Result<Value> {
    serde_json::from_slice(&out.stdout).map_err(|e| Error::System(format!("gh json: {e}")))
}

impl Gh {
    /// `gh pr list --json ...`.
    pub fn pr_list_json(&self, dir: &Path, state: &str, limit: u32) -> Result<Value> {
        let out = super::github::run(
            dir,
            &[
                "pr",
                "list",
                "--state",
                state,
                "--limit",
                &limit.to_string(),
                "--json",
                "number,title,author,labels,isDraft,state,updatedAt,url",
            ],
        )?;
        json_out(out)
    }

    /// `gh pr view <n> --json ...`.
    pub fn pr_view_json(&self, dir: &Path, number: u64) -> Result<Value> {
        let out = super::github::run(
            dir,
            &[
                "pr", "view", &number.to_string(), "--json",
                "number,title,body,author,state,labels,comments,url,additions,deletions,changedFiles,createdAt,updatedAt",
            ],
        )?;
        json_out(out)
    }

    /// `gh issue list --json ...`.
    pub fn issue_list_json(&self, dir: &Path, state: &str, limit: u32) -> Result<Value> {
        let out = super::github::run(
            dir,
            &[
                "issue",
                "list",
                "--state",
                state,
                "--limit",
                &limit.to_string(),
                "--json",
                "number,title,author,labels,state,updatedAt,url",
            ],
        )?;
        json_out(out)
    }

    /// `gh issue view <n> --json ...`.
    pub fn issue_view_json(&self, dir: &Path, number: u64) -> Result<Value> {
        let out = super::github::run(
            dir,
            &[
                "issue",
                "view",
                &number.to_string(),
                "--json",
                "number,title,body,author,state,labels,comments,url,createdAt,updatedAt",
            ],
        )?;
        json_out(out)
    }

    /// `gh api notifications` raw JSON array.
    pub fn notif_list_json(&self) -> Result<Value> {
        let out = super::github::run_timeout(
            Path::new("."),
            &["api", "notifications", "--paginate", "-q", ".[:50]"],
            Duration::from_secs(20),
        )?;
        json_out(out)
    }

    /// `gh run list --json ...`.
    pub fn run_list_json(&self, dir: &Path, limit: u32) -> Result<Value> {
        let out = super::github::run(
            dir,
            &[
                "run",
                "list",
                "--limit",
                &limit.to_string(),
                "--json",
                "databaseId,displayTitle,status,conclusion,workflowName,headBranch,url,createdAt",
            ],
        )?;
        json_out(out)
    }

    /// `gh release list --json ...`.
    pub fn release_list_json(&self, dir: &Path, limit: u32) -> Result<Value> {
        let out = super::github::run(
            dir,
            &[
                "release",
                "list",
                "--limit",
                &limit.to_string(),
                "--json",
                "tagName,name,publishedAt,isDraft,url",
            ],
        )?;
        json_out(out)
    }

    /// `gh repo view --json ...`.
    pub fn repo_view_json(&self, dir: &Path) -> Result<Value> {
        let out = super::github::run(
            dir,
            &[
                "repo", "view", "--json",
                "nameWithOwner,description,stargazerCount,forkCount,primaryLanguage,defaultBranchRef,url,homepage",
            ],
        )?;
        json_out(out)
    }
}
