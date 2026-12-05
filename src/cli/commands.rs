//! Subcommand handlers for the non-interactive CLI.
//! Each returns `CliResult<()>`; JSON/text emission goes through `emit`.

use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::fmt::*;
use super::{
    emit, expect_empty, fail, list_opts, parse_u32, parse_u64, take_flag, take_opt, use_case,
    Cli, CliError, CliResult, GhUc,
};

/// `--body`/`-b` option.
fn take_body(args: &mut Vec<String>) -> Option<String> {
    take_opt(args, "--body").or_else(|| take_opt(args, "-b"))
}

/// Require `-y`/`--yes` for destructive ops (non-tty: no prompt).
fn require_yes(args: &mut Vec<String>, what: &str) -> CliResult<()> {
    if take_flag(args, "-y") || take_flag(args, "--yes") {
        Ok(())
    } else {
        Err(CliError::Usage(format!(
            "{what} is destructive — pass -y/--yes to confirm"
        )))
    }
}

/// First positional arg as u64.
fn num_arg(args: &mut Vec<String>, usage: &str) -> CliResult<u64> {
    let n = args
        .first()
        .cloned()
        .ok_or_else(|| CliError::Usage(usage.into()))?;
    let num = parse_u64(&n, "number")?;
    args.remove(0);
    Ok(num)
}

pub(crate) fn pr_cmd(
    gh: &GhUc,
    dir: &Path,
    args: &mut Vec<String>,
    cli: &Cli,
) -> CliResult<()> {
    match args.first().map(String::as_str) {
        Some("list") | None => {
            args.drain(..1.min(args.len()));
            let (state, limit) = list_opts(args)?;
            let watch = take_flag(args, "--watch");
            let interval = take_opt(args, "--interval");
            expect_empty(args)?;
            let interval = interval
                .map(|v| parse_u32(&v, "--interval").map(u64::from))
                .transpose()?
                .unwrap_or(10);
            if watch {
                return watch_loop(cli, interval, || {
                    gh.pr_list(dir, &state, limit).map_err(|e| fail(e.to_string()))
                }, format_prs);
            }
            let v = gh.pr_list(dir, &state, limit).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_prs)
        }
        Some("view") => {
            args.remove(0);
            let num = num_arg(args, "usage: cli-github pr view <number>")?;
            expect_empty(args)?;
            let v = gh.pr_view(dir, num).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_pr)
        }
        Some("create") => {
            args.remove(0);
            let title = take_opt(args, "--title")
                .ok_or_else(|| CliError::Usage("pr create requires --title".into()))?;
            let body = take_body(args).unwrap_or_default();
            let draft = take_flag(args, "--draft");
            let base = take_opt(args, "--base");
            expect_empty(args)?;
            let v = gh
                .pr_create(dir, &title, &body, draft, base.as_deref())
                .map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_output)
        }
        Some("checkout") => {
            args.remove(0);
            let num = num_arg(args, "usage: cli-github pr checkout <number>")?;
            expect_empty(args)?;
            let v = gh.pr_checkout(dir, num).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_output)
        }
        Some("diff") => {
            args.remove(0);
            let num = num_arg(args, "usage: cli-github pr diff <number> [--patch]")?;
            let patch = take_flag(args, "--patch");
            expect_empty(args)?;
            let v = gh.pr_diff(dir, num, patch).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_output)
        }
        Some("checks") => {
            args.remove(0);
            let num = num_arg(args, "usage: cli-github pr checks <number>")?;
            expect_empty(args)?;
            let v = gh.pr_checks(dir, num).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_output)
        }
        Some("merge") => {
            args.remove(0);
            let num = num_arg(args, "usage: cli-github pr merge <number> [--squash|--merge|--rebase] -y")?;
            let method = if take_flag(args, "--squash") {
                "squash"
            } else if take_flag(args, "--merge") {
                "merge"
            } else if take_flag(args, "--rebase") {
                "rebase"
            } else {
                "squash"
            };
            require_yes(args, "pr merge")?;
            expect_empty(args)?;
            let v = gh.pr_merge(dir, num, method).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_output)
        }
        Some("close") => {
            args.remove(0);
            let num = num_arg(args, "usage: cli-github pr close <number> -y")?;
            require_yes(args, "pr close")?;
            expect_empty(args)?;
            let v = gh.pr_close(dir, num).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_output)
        }
        Some(other) => Err(CliError::Usage(format!("unknown pr subcommand '{other}'"))),
    }
}

pub(crate) fn issue_cmd(
    gh: &GhUc,
    dir: &Path,
    args: &mut Vec<String>,
    cli: &Cli,
) -> CliResult<()> {
    match args.first().map(String::as_str) {
        Some("list") | None => {
            args.drain(..1.min(args.len()));
            let (state, limit) = list_opts(args)?;
            expect_empty(args)?;
            let v = gh
                .issue_list(dir, &state, limit)
                .map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_issues)
        }
        Some("view") => {
            args.remove(0);
            let num = num_arg(args, "usage: cli-github issue view <number>")?;
            expect_empty(args)?;
            let v = gh.issue_view(dir, num).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_issue)
        }
        Some("create") => {
            args.remove(0);
            let title = take_opt(args, "--title")
                .ok_or_else(|| CliError::Usage("issue create requires --title".into()))?;
            let body = take_body(args).unwrap_or_default();
            expect_empty(args)?;
            let v = gh
                .issue_create(dir, &title, &body)
                .map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_output)
        }
        Some("close") => {
            args.remove(0);
            let num = num_arg(args, "usage: cli-github issue close <number> -y")?;
            require_yes(args, "issue close")?;
            expect_empty(args)?;
            let v = gh.issue_close(dir, num).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_output)
        }
        Some(other) => Err(CliError::Usage(format!(
            "unknown issue subcommand '{other}'"
        ))),
    }
}

/// `comment <n> -b <body> [--issue]` — pr or issue comment.
pub(crate) fn comment_cmd(
    gh: &GhUc,
    dir: &Path,
    args: &mut Vec<String>,
    cli: &Cli,
) -> CliResult<()> {
    let num = num_arg(args, "usage: cli-github comment <number> -b <body> [--issue]")?;
    let body = take_body(args)
        .ok_or_else(|| CliError::Usage("comment requires -b/--body".into()))?;
    let kind = if take_flag(args, "--issue") { "issue" } else { "pr" };
    expect_empty(args)?;
    let v = gh
        .comment(dir, kind, num, &body)
        .map_err(|e| fail(e.to_string()))?;
    emit(cli, &v, format_output)
}

/// `review <n> [--approve|--request-changes|--comment] [-b body]` (PRs only).
pub(crate) fn review_cmd(
    gh: &GhUc,
    dir: &Path,
    args: &mut Vec<String>,
    cli: &Cli,
) -> CliResult<()> {
    if take_flag(args, "--issue") {
        return Err(CliError::Usage(
            "review is only for pull requests (use `comment --issue`)".into(),
        ));
    }
    let num = num_arg(args, "usage: cli-github review <number> [--approve|--request-changes|--comment] [-b body]")?;
    let action = if take_flag(args, "--approve") {
        "approve"
    } else if take_flag(args, "--request-changes") {
        "request-changes"
    } else {
        "comment"
    };
    let body = take_body(args);
    expect_empty(args)?;
    let v = gh
        .review(dir, num, action, body.as_deref())
        .map_err(|e| fail(e.to_string()))?;
    emit(cli, &v, format_output)
}

/// `search <query…> [--type prs|issues|code|repos] [--limit N]`.
pub(crate) fn search_cmd(
    gh: &GhUc,
    _dir: &Path,
    args: &mut Vec<String>,
    cli: &Cli,
) -> CliResult<()> {
    let kind = take_opt(args, "--type").unwrap_or_else(|| "prs".into());
    if !matches!(kind.as_str(), "prs" | "issues" | "code" | "repos") {
        return Err(CliError::Usage(format!(
            "invalid --type '{kind}' (prs|issues|code|repos)"
        )));
    }
    let limit = match take_opt(args, "--limit") {
        Some(v) => parse_u32(&v, "--limit")?,
        None => 20,
    };
    // Remaining positional args = the query (joined with spaces).
    let query = args.join(" ");
    args.clear();
    if query.is_empty() {
        return Err(CliError::Usage("usage: cli-github search <query> [--type prs|issues|code|repos]".into()));
    }
    let v = gh
        .search(&query, &kind, limit)
        .map_err(|e| fail(e.to_string()))?;
    emit(cli, &v, move |v| format_search(&kind, v))
}

/// `repo view|create|clone …` (bare `repo` = view).
pub(crate) fn repo_cmd(
    gh: &GhUc,
    dir: &Path,
    args: &mut Vec<String>,
    cli: &Cli,
) -> CliResult<()> {
    match args.first().map(String::as_str) {
        Some("create") => {
            args.remove(0);
            let name = args
                .first()
                .cloned()
                .ok_or_else(|| CliError::Usage("usage: cli-github repo create <name> [--private|--public]".into()))?;
            args.remove(0);
            let private = !take_flag(args, "--public");
            take_flag(args, "--private");
            expect_empty(args)?;
            let v = gh.repo_create(&name, private).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_output)
        }
        Some("clone") => {
            args.remove(0);
            let name = args
                .first()
                .cloned()
                .ok_or_else(|| CliError::Usage("usage: cli-github repo clone <name>".into()))?;
            args.remove(0);
            expect_empty(args)?;
            let v = gh.repo_clone(dir, &name).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_output)
        }
        Some("view") | None => {
            args.drain(..1.min(args.len()));
            expect_empty(args)?;
            let v = gh.repo_view(dir).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_repo)
        }
        Some(other) => Err(CliError::Usage(format!("unknown repo subcommand '{other}'"))),
    }
}

/// `notif list [--watch] [--interval N]`.
pub(crate) fn notif_cmd(gh: &GhUc, args: &mut Vec<String>, cli: &Cli) -> CliResult<()> {
    if args.first().map(String::as_str) == Some("list") {
        args.remove(0);
    }
    let watch = take_flag(args, "--watch");
    let interval = take_opt(args, "--interval");
    expect_empty(args)?;
    let interval = interval
        .map(|v| parse_u32(&v, "--interval").map(u64::from))
        .transpose()?
        .unwrap_or(10);
    if watch {
        return watch_loop(cli, interval, || {
            gh.notif_list().map_err(|e| fail(e.to_string()))
        }, format_notifs);
    }
    let v = gh.notif_list().map_err(|e| fail(e.to_string()))?;
    emit(cli, &v, format_notifs)
}

/// `actions [--limit N] [--watch] [--interval N]`.
pub(crate) fn actions_cmd(
    gh: &GhUc,
    dir: &Path,
    args: &mut Vec<String>,
    cli: &Cli,
) -> CliResult<()> {
    if args.first().map(String::as_str) == Some("list") {
        args.remove(0);
    }
    let limit = match take_opt(args, "--limit") {
        Some(v) => parse_u32(&v, "--limit")?,
        None => 20,
    };
    let watch = take_flag(args, "--watch");
    let interval = take_opt(args, "--interval");
    expect_empty(args)?;
    let interval = interval
        .map(|v| parse_u32(&v, "--interval").map(u64::from))
        .transpose()?
        .unwrap_or(10);
    if watch {
        return watch_loop(cli, interval, || {
            gh.run_list(dir, limit).map_err(|e| fail(e.to_string()))
        }, format_runs);
    }
    let v = gh.run_list(dir, limit).map_err(|e| fail(e.to_string()))?;
    emit(cli, &v, format_runs)
}

/// `release [list] [--limit N]`.
pub(crate) fn release_cmd(
    gh: &GhUc,
    dir: &Path,
    args: &mut Vec<String>,
    cli: &Cli,
) -> CliResult<()> {
    if args.first().map(String::as_str) == Some("list") {
        args.remove(0);
    }
    let limit = match take_opt(args, "--limit") {
        Some(v) => parse_u32(&v, "--limit")?,
        None => 20,
    };
    expect_empty(args)?;
    let v = gh
        .release_list(dir, limit)
        .map_err(|e| fail(e.to_string()))?;
    emit(cli, &v, format_releases)
}

/// `open <pr|issue|pull> <number>` — open in browser.
pub(crate) fn open_cmd(gh: &GhUc, dir: &Path, args: &[String], cli: &Cli) -> CliResult<()> {
    let kind = args.first().cloned().unwrap_or_default();
    let n = args.get(1).cloned().unwrap_or_default();
    if !matches!(kind.as_str(), "pr" | "issue" | "pull") || n.is_empty() {
        return Err(CliError::Usage(
            "usage: cli-github open <pr|issue> <number>".into(),
        ));
    }
    let kind = if kind == "pull" { "pr" } else { kind.as_str() };
    let num = parse_u64(&n, "number")?;
    gh.open_web(dir, kind, num)
        .map_err(|e| fail(e.to_string()))?;
    println!("opened {kind} #{num} in browser");
    let _ = cli;
    Ok(())
}

/// `status` — gh auth/repo probe summary.
pub(crate) fn status_cmd(dir: &Path, cli: &Cli) -> CliResult<()> {
    let mut probe = use_case();
    probe.probe(dir);
    if cli.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "authed": probe.authed(),
                "status": probe.status(),
                "repo": probe.repo_name(),
            }))
            .unwrap_or_default()
        );
    } else {
        println!("{}", probe.status());
    }
    Ok(())
}

/// Shared watch loop — refetch + emit every `interval` seconds.
fn watch_loop(
    cli: &Cli,
    interval: u64,
    mut fetch: impl FnMut() -> CliResult<Value>,
    fmt: fn(&Value) -> String,
) -> CliResult<()> {
    if interval == 0 {
        return Err(CliError::Usage("--interval must be > 0".into()));
    }
    let mut poll = 0u64;
    loop {
        poll += 1;
        match fetch() {
            Ok(v) => {
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                } else {
                    let ts = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    println!("\n=== poll {poll} @ {ts} (every {interval}s) ===\n{}", fmt(&v));
                }
            }
            Err(e) => eprintln!("poll {poll}: {e}"),
        }
        std::thread::sleep(Duration::from_secs(interval));
    }
}
