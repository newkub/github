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

pub(crate) const USAGE: &str = "\
usage: cli-github [--data-dir <path>] <command> [options] [--json]

commands:
  pr list [--state open|closed|all] [--limit N]
  pr view <number>
  issue list [--state open|closed|all] [--limit N]
  issue view <number>
  notif list
  actions [--limit N]        workflow runs
  release list [--limit N]
  repo view
  open <pr|issue> <number>   open in browser
  status                     gh auth/repo status
  (no command)               launch interactive TUI

global options:
  --data-dir <path>   state dir (env CLI_GITHUB_HOME, default ~/cli-github)
  --dir <path>        repo dir for gh commands (default: cwd)
  --json, -j          machine-readable output
";
