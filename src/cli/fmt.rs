//! Text formatters + usage text for the non-interactive CLI.
//! Used when `--json` is absent.

use serde_json::Value;

fn arr(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}

fn s(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn labels(v: &Value) -> String {
    v.get("labels")
        .and_then(Value::as_array)
        .map(|ls| {
            ls.iter()
                .filter_map(|l| l.get("name").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join(",")
        })
        .unwrap_or_default()
}

fn author(v: &Value) -> String {
    v.get("author")
        .and_then(|a| a.get("login"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

pub(crate) fn format_prs(v: &Value) -> String {
    let mut out = String::new();
    for p in arr(v) {
        let draft = if p.get("isDraft").and_then(Value::as_bool).unwrap_or(false) {
            " [draft]"
        } else {
            ""
        };
        out.push_str(&format!(
            "#{}{} {} — {} ({})\n",
            p.get("number").and_then(Value::as_u64).unwrap_or(0),
            draft,
            s(p, "title"),
            author(p),
            labels(p)
        ));
    }
    if out.is_empty() {
        "no pull requests\n".into()
    } else {
        out
    }
}

pub(crate) fn format_issues(v: &Value) -> String {
    let mut out = String::new();
    for i in arr(v) {
        out.push_str(&format!(
            "#{} {} — {} ({})\n",
            i.get("number").and_then(Value::as_u64).unwrap_or(0),
            s(i, "title"),
            author(i),
            labels(i)
        ));
    }
    if out.is_empty() {
        "no issues\n".into()
    } else {
        out
    }
}

pub(crate) fn format_notifs(v: &Value) -> String {
    let mut out = String::new();
    for n in arr(v) {
        let repo = n
            .get("repository")
            .and_then(|r| r.get("full_name"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let title = n
            .get("subject")
            .and_then(|t| t.get("title"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let unread = if n.get("unread").and_then(Value::as_bool).unwrap_or(false) {
            "●"
        } else {
            " "
        };
        out.push_str(&format!("{unread} {repo}: {title}\n"));
    }
    if out.is_empty() {
        "no notifications\n".into()
    } else {
        out
    }
}

pub(crate) fn format_runs(v: &Value) -> String {
    let mut out = String::new();
    for r in arr(v) {
        let status = r.get("conclusion").and_then(Value::as_str).unwrap_or("");
        let status = if status.is_empty() {
            s(r, "status")
        } else {
            status.to_string()
        };
        out.push_str(&format!(
            "{} [{}] {} · {}\n",
            s(r, "displayTitle"),
            status,
            s(r, "workflowName"),
            s(r, "headBranch")
        ));
    }
    if out.is_empty() {
        "no workflow runs\n".into()
    } else {
        out
    }
}

pub(crate) fn format_releases(v: &Value) -> String {
    let mut out = String::new();
    for r in arr(v) {
        let draft = if r.get("isDraft").and_then(Value::as_bool).unwrap_or(false) {
            " [draft]"
        } else {
            ""
        };
        let date = s(r, "publishedAt");
        out.push_str(&format!(
            "{} {}{} ({})\n",
            s(r, "tagName"),
            s(r, "name"),
            draft,
            date.chars().take(10).collect::<String>()
        ));
    }
    if out.is_empty() {
        "no releases\n".into()
    } else {
        out
    }
}

pub(crate) fn format_repo(v: &Value) -> String {
    let lang = v
        .get("primaryLanguage")
        .and_then(|l| l.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("");
    format!(
        "{}\n{}\nbranch: {}\nstars: {}  forks: {}\nlanguage: {}\nurl: {}\n",
        s(v, "nameWithOwner"),
        s(v, "description"),
        v.get("defaultBranchRef")
            .and_then(|b| b.get("name"))
            .and_then(Value::as_str)
            .unwrap_or(""),
        v.get("stargazerCount").and_then(Value::as_u64).unwrap_or(0),
        v.get("forkCount").and_then(Value::as_u64).unwrap_or(0),
        lang,
        s(v, "url")
    )
}

/// Shared detail formatter for `pr view` / `issue view`.
pub(crate) fn format_detail(v: &Value, kind: &str) -> String {
    let mut out = format!(
        "#{} {} — {} ({})\nstate: {}  author: {}\nurl: {}\n\n{}\n",
        v.get("number").and_then(Value::as_u64).unwrap_or(0),
        kind,
        s(v, "title"),
        labels(v),
        s(v, "state"),
        author(v),
        s(v, "url"),
        s(v, "body")
    );
    if let Some(comments) = v.get("comments").and_then(Value::as_array) {
        for c in comments {
            let who = c
                .get("author")
                .and_then(|a| a.get("login"))
                .and_then(Value::as_str)
                .unwrap_or("?");
            out.push_str(&format!("\n--- {} ---\n{}\n", who, s(c, "body")));
        }
    }
    out
}

pub(crate) fn format_pr(v: &Value) -> String {
    format_detail(v, "pull request")
}

pub(crate) fn format_issue(v: &Value) -> String {
    format_detail(v, "issue")
}

/// Write-op results — gh stdout wrapped as `{"output": "…"}`.
pub(crate) fn format_output(v: &Value) -> String {
    let out = s(v, "output");
    if out.is_empty() {
        "done\n".into()
    } else if out.ends_with('\n') {
        out
    } else {
        format!("{out}\n")
    }
}

/// `gh search` results — shape depends on `--type`.
pub(crate) fn format_search(kind: &str, v: &Value) -> String {
    let mut out = String::new();
    for item in arr(v) {
        match kind {
            "code" => {
                let repo = item
                    .get("repository")
                    .and_then(|r| r.get("nameWithOwner"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                out.push_str(&format!("{} {}\n", repo, s(item, "path")));
            }
            "repos" => {
                let priv_ = if item.get("isPrivate").and_then(Value::as_bool).unwrap_or(false) {
                    " [private]"
                } else {
                    ""
                };
                out.push_str(&format!(
                    "{}{} {} — {} ({})\n",
                    s(item, "fullName"),
                    priv_,
                    item.get("stargazersCount").and_then(Value::as_u64).unwrap_or(0),
                    s(item, "description"),
                    s(item, "url")
                ));
            }
            // prs / issues share the same field names.
            _ => {
                out.push_str(&format!(
                    "#{} {} — {} ({}) {}\n",
                    item.get("number").and_then(Value::as_u64).unwrap_or(0),
                    s(item, "title"),
                    author(item),
                    s(item, "state"),
                    s(item, "url")
                ));
            }
        }
    }
    if out.is_empty() {
        "no results\n".into()
    } else {
        out
    }
}

pub(crate) const USAGE: &str = "\
usage: cli-github [--data-dir <path>] <command> [options] [--json]

commands:
  pr list [--state open|closed|all] [--limit N] [--watch] [--interval S]
  pr view <number>
  pr create --title <t> [--body <b>] [--draft] [--base <branch>]
  pr checkout|diff|checks <number>        (diff accepts --patch)
  pr merge <number> [--squash|--merge|--rebase] -y
  pr close <number> -y
  issue list [--state open|closed|all] [--limit N]
  issue view <number>
  issue create --title <t> [--body <b>]
  issue close <number> -y
  comment <number> -b <body> [--issue]    comment on a PR (default) or issue
  review <number> [--approve|--request-changes|--comment] [-b <body>]
  search <query…> [--type prs|issues|code|repos] [--limit N]
  notif list [--watch] [--interval S]
  actions [--limit N] [--watch] [--interval S]   workflow runs
  release list [--limit N]
  repo [view]                             repo info (bare `repo` = view)
  repo create <name> [--private|--public]
  repo clone <name>
  open <pr|issue> <number>   open in browser
  status                     gh auth/repo status
  (no command)               launch interactive TUI

global options:
  --data-dir <path>   state dir (env CLI_GITHUB_HOME, default ~/cli-github)
  --dir <path>        repo dir for gh commands (default: cwd)
  --json, -j          machine-readable output
  -y, --yes           confirm destructive ops (merge/close)
";
