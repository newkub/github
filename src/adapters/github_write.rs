//! GitHub write/search operations — `gh` CLI wrappers for the
//! non-interactive CLI (`pr create`, `comment`, `review`, `merge`,
//! `close`, `search`, `repo create/clone`, …). All return `Value` so the
//! CLI can emit either `--json` or text.

use std::path::Path;

use serde_json::{json, Value};

use crate::shared::kernel::Result;

use super::gh::{run_gh_owned, run_gh_text};
use super::github::Gh;

/// Wrap a text-producing `gh` result as `{"output": "…"}`.
fn text_value(text: String) -> Value {
    json!({ "output": text })
}

/// Push `args` through `run_gh_text` and wrap as `{"output": …}`.
fn text_op(dir: &Path, args: &[String]) -> Result<Value> {
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    run_gh_text(dir, &refs).map(text_value)
}

impl Gh {
    /// `gh pr create --title … --body … [--draft] [--base …]`.
    pub fn pr_create(
        &self,
        dir: &Path,
        title: &str,
        body: &str,
        draft: bool,
        base: Option<&str>,
    ) -> Result<Value> {
        let mut args = vec![
            "pr".into(),
            "create".into(),
            "--title".into(),
            title.into(),
            "--body".into(),
            body.into(),
        ];
        if draft {
            args.push("--draft".into());
        }
        if let Some(b) = base {
            args.push("--base".into());
            args.push(b.into());
        }
        text_op(dir, &args)
    }

    /// `gh issue create --title … --body …`.
    pub fn issue_create(&self, dir: &Path, title: &str, body: &str) -> Result<Value> {
        text_op(
            dir,
            &[
                "issue".into(),
                "create".into(),
                "--title".into(),
                title.into(),
                "--body".into(),
                body.into(),
            ],
        )
    }

    /// `gh pr checkout <n>`.
    pub fn pr_checkout(&self, dir: &Path, number: u64) -> Result<Value> {
        text_op(
            dir,
            &[
                "pr".into(),
                "checkout".into(),
                number.to_string(),
            ],
        )
    }

    /// `gh pr diff <n>` — always patch output; `patch` accepted for CLI
    /// compat (gh has no separate flag).
    pub fn pr_diff(&self, dir: &Path, number: u64, _patch: bool) -> Result<Value> {
        text_op(
            dir,
            &["pr".into(), "diff".into(), number.to_string()],
        )
    }

    /// `gh pr checks <n>`.
    pub fn pr_checks(&self, dir: &Path, number: u64) -> Result<Value> {
        text_op(
            dir,
            &["pr".into(), "checks".into(), number.to_string()],
        )
    }

    /// `gh pr comment <n> -b <body>` / `gh issue comment <n> -b <body>`.
    pub fn comment(&self, dir: &Path, kind: &str, number: u64, body: &str) -> Result<Value> {
        text_op(
            dir,
            &[
                kind.into(),
                "comment".into(),
                number.to_string(),
                "--body".into(),
                body.into(),
            ],
        )
    }

    /// `gh pr review <n> --<action> [-b <body>]`.
    /// `action` ∈ approve|request-changes|comment.
    pub fn review(
        &self,
        dir: &Path,
        number: u64,
        action: &str,
        body: Option<&str>,
    ) -> Result<Value> {
        let flag = match action {
            "approve" => "--approve",
            "request-changes" => "--request-changes",
            _ => "--comment",
        };
        let mut args = vec![
            "pr".into(),
            "review".into(),
            number.to_string(),
            flag.into(),
        ];
        if let Some(b) = body {
            args.push("--body".into());
            args.push(b.into());
        }
        text_op(dir, &args)
    }

    /// `gh pr merge <n> --<method>` (method ∈ squash|merge|rebase).
    pub fn pr_merge(&self, dir: &Path, number: u64, method: &str) -> Result<Value> {
        text_op(
            dir,
            &[
                "pr".into(),
                "merge".into(),
                number.to_string(),
                format!("--{method}"),
            ],
        )
    }

    /// `gh pr close <n>`.
    pub fn pr_close(&self, dir: &Path, number: u64) -> Result<Value> {
        text_op(
            dir,
            &["pr".into(), "close".into(), number.to_string()],
        )
    }

    /// `gh issue close <n>`.
    pub fn issue_close(&self, dir: &Path, number: u64) -> Result<Value> {
        text_op(
            dir,
            &["issue".into(), "close".into(), number.to_string()],
        )
    }

    /// `gh search <prs|issues|code|repos> <query> --json … --limit N`.
    pub fn search(&self, query: &str, kind: &str, limit: u32) -> Result<Value> {
        let fields = match kind {
            "code" => "path,repository",
            "repos" => "fullName,description,stargazersCount,url,isPrivate",
            _ => "number,title,url,author,state,updatedAt",
        };
        let out = run_gh_owned(
            Path::new("."),
            &[
                "search".into(),
                kind.into(),
                query.into(),
                "--limit".into(),
                limit.to_string(),
                "--json".into(),
                fields.into(),
            ],
        )?;
        serde_json::from_slice(&out.stdout)
            .map_err(|e| crate::shared::kernel::Error::System(format!("gh json: {e}")))
    }

    /// `gh repo create <name> [--private|--public]`.
    pub fn repo_create(&self, name: &str, private: bool) -> Result<Value> {
        let mut args = vec!["repo".into(), "create".into(), name.into()];
        args.push(if private { "--private" } else { "--public" }.into());
        text_op(Path::new("."), &args)
    }

    /// `gh repo clone <name>` into `dir`.
    pub fn repo_clone(&self, dir: &Path, name: &str) -> Result<Value> {
        text_op(dir, &["repo".into(), "clone".into(), name.into()])
    }
}
