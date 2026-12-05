//! Write/search subcommand handlers — `comment`, `review`, `search`,
//! `repo create|clone|view`. Split from `commands.rs`.

use std::path::Path;

use super::fmt::*;
use super::{
    emit, expect_empty, fail, num_arg, parse_u32, take_body, take_flag, take_opt, Cli, CliError,
    CliResult, GhUc,
};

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
