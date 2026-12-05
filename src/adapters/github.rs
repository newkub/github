//! GitHub integration — shells out to `gh` CLI (auth, PRs, issues,
//! notifications). No token handling needed when `gh auth login` is done.

use std::path::Path;

use serde_json::Value;

use crate::shared::kernel::Result;

use super::gh::run_gh;

/// GitHub repo context for the current dir.
#[derive(Debug, Clone)]
pub struct Repo {
    /// `owner/name`.
    pub name: String,
    /// Default branch.
    pub branch: String,
    /// Star count.
    pub stars: u64,
    /// Fork count.
    pub forks: u64,
    /// Primary language.
    pub language: String,
    /// Description.
    pub description: String,
}

/// Auth + repo state.
#[derive(Debug, Default)]
pub struct Gh {
    /// `gh` available on PATH.
    pub available: bool,
    /// Logged in via `gh auth`.
    pub authed: bool,
    /// Detected repo (`gh repo view`).
    pub repo: Option<Repo>,
    /// Status line for the info pane.
    pub status: String,
}

impl Gh {
    /// Probe gh + auth + repo for `dir`.
    #[must_use]
    pub fn probe(dir: &Path) -> Self {
        let available = std::process::Command::new("gh")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        let mut gh = Self {
            available,
            ..Self::default()
        };
        if !gh.available {
            gh.status = "gh CLI not found — install from cli.github.com".into();
            return gh;
        }
        gh.authed = run_gh(dir, &["auth", "status"])
            .map(|o| o.status.success())
            .unwrap_or(false);
        if !gh.authed {
            gh.status = "not logged in — run `gh auth login`".into();
            return gh;
        }
        if let Ok(out) = run_gh(
            dir,
            &["repo", "view", "--json", "nameWithOwner,defaultBranchRef,stargazerCount,forkCount,primaryLanguage,description"],
        ) {
            if let Ok(v) = serde_json::from_slice::<Value>(&out.stdout) {
                gh.repo = Some(Repo {
                    name: v["nameWithOwner"].as_str().unwrap_or("").to_string(),
                    branch: v["defaultBranchRef"]["name"]
                        .as_str()
                        .unwrap_or("main")
                        .to_string(),
                    stars: v["stargazerCount"].as_u64().unwrap_or(0),
                    forks: v["forkCount"].as_u64().unwrap_or(0),
                    language: v["primaryLanguage"]["name"]
                        .as_str()
                        .unwrap_or("")
                        .to_string(),
                    description: v["description"].as_str().unwrap_or("").to_string(),
                });
            }
        }
        gh.status = "ready".into();
        gh
    }

    /// Pull requests as display rows `(number, title, author, labels)`.
    pub fn open_web(&self, dir: &Path, kind: &str, number: u64) -> Result<()> {
        run_gh(dir, &[kind, "view", &number.to_string(), "--web"]).map(|_| ())
    }
}

impl crate::application::ports::GithubOps for Gh {
    fn probe(&mut self, dir: &Path) {
        *self = Gh::probe(dir);
    }
    fn authed(&self) -> bool {
        self.authed
    }
    fn status(&self) -> &str {
        &self.status
    }
    fn repo_name(&self) -> Option<String> {
        self.repo.as_ref().map(|r| r.name.clone())
    }
    fn rows(&self, tab: usize, dir: &Path) -> Vec<(u64, String, String, String)> {
        match tab {
            0 => self.prs(dir).unwrap_or_default(),
            1 => self.issues(dir).unwrap_or_default(),
            2 => self
                .notifications()
                .unwrap_or_default()
                .into_iter()
                .map(|(repo, title, unread)| {
                    (
                        0,
                        format!("{}{} {}", if unread { "● " } else { "  " }, repo, title),
                        String::new(),
                        String::new(),
                    )
                })
                .collect(),
            3 => self
                .runs(dir)
                .unwrap_or_default()
                .into_iter()
                .map(|(wf, title, status, branch)| {
                    (
                        0,
                        format!("{title} [{status}]"),
                        format!("{wf} · {branch}"),
                        String::new(),
                    )
                })
                .collect(),
            4 => self
                .releases(dir)
                .unwrap_or_default()
                .into_iter()
                .map(|(tag, name, date)| (0, format!("{tag} {name}"), String::new(), date))
                .collect(),
            5 => self
                .commits(dir)
                .unwrap_or_default()
                .into_iter()
                .map(|(sha, msg, author, date)| (0, format!("{sha} {msg}"), author, date))
                .collect(),
            _ => self
                .repo
                .as_ref()
                .map(|r| {
                    vec![
                        (
                            0,
                            format!("{} — {}", r.name, r.description),
                            String::new(),
                            String::new(),
                        ),
                        (
                            0,
                            format!("branch: {}", r.branch),
                            String::new(),
                            String::new(),
                        ),
                        (
                            0,
                            format!("stars: {}  forks: {}", r.stars, r.forks),
                            String::new(),
                            String::new(),
                        ),
                        (
                            0,
                            format!("language: {}", r.language),
                            String::new(),
                            String::new(),
                        ),
                    ]
                })
                .unwrap_or_default(),
        }
    }
    fn open_web(&self, dir: &Path, kind: &str, number: u64) -> Result<()> {
        Gh::open_web(self, dir, kind, number)
    }
    fn pr_list(&self, dir: &Path, state: &str, limit: u32) -> Result<serde_json::Value> {
        self.pr_list_json(dir, state, limit)
    }
    fn pr_view(&self, dir: &Path, number: u64) -> Result<serde_json::Value> {
        self.pr_view_json(dir, number)
    }
    fn issue_list(&self, dir: &Path, state: &str, limit: u32) -> Result<serde_json::Value> {
        self.issue_list_json(dir, state, limit)
    }
    fn issue_view(&self, dir: &Path, number: u64) -> Result<serde_json::Value> {
        self.issue_view_json(dir, number)
    }
    fn notif_list(&self) -> Result<serde_json::Value> {
        self.notif_list_json()
    }
    fn run_list(&self, dir: &Path, limit: u32) -> Result<serde_json::Value> {
        self.run_list_json(dir, limit)
    }
    fn release_list(&self, dir: &Path, limit: u32) -> Result<serde_json::Value> {
        self.release_list_json(dir, limit)
    }
    fn repo_view(&self, dir: &Path) -> Result<serde_json::Value> {
        self.repo_view_json(dir)
    }
    fn pr_create(
        &self,
        dir: &Path,
        title: &str,
        body: &str,
        draft: bool,
        base: Option<&str>,
    ) -> Result<serde_json::Value> {
        self.pr_create(dir, title, body, draft, base)
    }
    fn issue_create(&self, dir: &Path, title: &str, body: &str) -> Result<serde_json::Value> {
        self.issue_create(dir, title, body)
    }
    fn pr_checkout(&self, dir: &Path, number: u64) -> Result<serde_json::Value> {
        self.pr_checkout(dir, number)
    }
    fn pr_diff(&self, dir: &Path, number: u64, patch: bool) -> Result<serde_json::Value> {
        self.pr_diff(dir, number, patch)
    }
    fn pr_checks(&self, dir: &Path, number: u64) -> Result<serde_json::Value> {
        self.pr_checks(dir, number)
    }
    fn comment(&self, dir: &Path, kind: &str, number: u64, body: &str) -> Result<Value> {
        self.comment(dir, kind, number, body)
    }
    fn review(
        &self,
        dir: &Path,
        number: u64,
        action: &str,
        body: Option<&str>,
    ) -> Result<serde_json::Value> {
        self.review(dir, number, action, body)
    }
    fn pr_merge(&self, dir: &Path, number: u64, method: &str) -> Result<serde_json::Value> {
        self.pr_merge(dir, number, method)
    }
    fn pr_close(&self, dir: &Path, number: u64) -> Result<serde_json::Value> {
        self.pr_close(dir, number)
    }
    fn issue_close(&self, dir: &Path, number: u64) -> Result<serde_json::Value> {
        self.issue_close(dir, number)
    }
    fn search(&self, query: &str, kind: &str, limit: u32) -> Result<serde_json::Value> {
        self.search(query, kind, limit)
    }
    fn repo_create(&self, name: &str, private: bool) -> Result<serde_json::Value> {
        self.repo_create(name, private)
    }
    fn repo_clone(&self, dir: &Path, name: &str) -> Result<serde_json::Value> {
        self.repo_clone(dir, name)
    }
}
