//! Non-interactive CLI mode — `cli-github <sub> …` prints text or `--json`.
//! Every subcommand routes through the `GithubUseCase` port (never adapters
//! directly), same as the TUI.

use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::Value;

mod fmt;
use fmt::*;

use crate::application::github::GithubUseCase;
use crate::application::paths;

/// Parsed CLI invocation.
pub struct Cli {
    /// Remaining args after global flags.
    pub args: Vec<String>,
    /// `--json` output flag.
    pub json: bool,
}

/// Entry point — returns the process exit code.
pub fn run() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();

    // Global flag: `--data-dir <path>` / `--data-dir=<path>` (any position).
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--data-dir" {
            if let Some(p) = args.get(i + 1) {
                paths::set_data_dir(PathBuf::from(p));
                args.drain(i..=i + 1);
                continue;
            }
        } else if let Some(p) = args[i].strip_prefix("--data-dir=") {
            paths::set_data_dir(PathBuf::from(p));
            args.remove(i);
            continue;
        }
        i += 1;
    }

    let json = take_flag(&mut args, "--json") || take_flag(&mut args, "-j");
    let cli = Cli { args, json };

    match dispatch(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(CliError::Usage(msg)) => {
            eprintln!("{msg}");
            eprint!("{}", USAGE);
            ExitCode::from(2)
        }
        Err(CliError::Failed(msg)) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}

/// CLI failure kinds.
enum CliError {
    /// Bad invocation — print usage, exit 2.
    Usage(String),
    /// Runtime failure — print error, exit 1.
    Failed(String),
}

type CliResult<T> = std::result::Result<T, CliError>;

fn fail(msg: impl Into<String>) -> CliError {
    CliError::Failed(msg.into())
}

/// Remove `--flag` (first occurrence); returns whether it was present.
fn take_flag(args: &mut Vec<String>, flag: &str) -> bool {
    if let Some(i) = args.iter().position(|a| a == flag) {
        args.remove(i);
        true
    } else {
        false
    }
}

/// Pop a `--name <value>` or `--name=<value>` option.
fn take_opt(args: &mut Vec<String>, name: &str) -> Option<String> {
    let eq = format!("{name}=");
    if let Some(i) = args.iter().position(|a| a == name) {
        if i + 1 < args.len() {
            let v = args[i + 1].clone();
            args.drain(i..=i + 1);
            return Some(v);
        }
        return None;
    }
    if let Some(i) = args.iter().position(|a| a.starts_with(&eq)) {
        let v = args[i][eq.len()..].to_string();
        args.remove(i);
        return Some(v);
    }
    None
}

fn parse_u64(s: &str, what: &str) -> CliResult<u64> {
    s.parse::<u64>()
        .map_err(|_| CliError::Usage(format!("invalid {what}: '{s}'")))
}

fn parse_u32(s: &str, what: &str) -> CliResult<u32> {
    s.parse::<u32>()
        .map_err(|_| CliError::Usage(format!("invalid {what}: '{s}'")))
}

/// Repo dir for `gh` — `--dir <path>` option or process cwd.
fn repo_dir(args: &mut Vec<String>) -> CliResult<PathBuf> {
    if let Some(d) = take_opt(args, "--dir") {
        return Ok(PathBuf::from(d));
    }
    if let Some(i) = args.iter().position(|a| a == "--dir") {
        args.remove(i); // missing value — fall through to cwd
    }
    std::env::current_dir().map_err(|e| fail(format!("cwd: {e}")))
}

/// Shared `--state`/`--limit` options for list commands.
fn list_opts(args: &mut Vec<String>) -> CliResult<(String, u32)> {
    let state = take_opt(args, "--state").unwrap_or_else(|| "open".into());
    if !matches!(state.as_str(), "open" | "closed" | "all") {
        return Err(CliError::Usage(format!(
            "invalid --state '{state}' (open|closed|all)"
        )));
    }
    let limit = match take_opt(args, "--limit") {
        Some(v) => parse_u32(&v, "--limit")?,
        None => 30,
    };
    Ok((state, limit))
}

/// Build the GitHub use case over the real `gh` adapter.
fn use_case() -> GithubUseCase<crate::adapters::github::Gh> {
    GithubUseCase::new(crate::adapters::github::Gh::default())
}

/// Emit `value`: pretty JSON when `--json`, else the text formatter.
fn emit(cli: &Cli, value: &Value, text: impl FnOnce(&Value) -> String) -> CliResult<()> {
    if cli.json {
        println!(
            "{}",
            serde_json::to_string_pretty(value).map_err(|e| fail(e.to_string()))?
        );
    } else {
        print!("{}", text(value));
    }
    Ok(())
}

fn dispatch(cli: &Cli) -> CliResult<()> {
    let mut args = cli.args.clone();
    let Some(cmd) = args.first().cloned() else {
        // No subcommand → interactive TUI is handled by main.rs before us;
        // reaching here means `cli-github` was invoked through the lib path.
        return Err(CliError::Usage("missing subcommand".into()));
    };
    args.remove(0);

    let gh = use_case();
    let dir = repo_dir(&mut args)?;

    match cmd.as_str() {
        "pr" | "prs" => pr_cmd(&gh, &dir, &mut args, cli),
        "issue" | "issues" => issue_cmd(&gh, &dir, &mut args, cli),
        "notif" | "notifications" => {
            if args.first().map(String::as_str) == Some("list") {
                args.remove(0);
            }
            expect_empty(&args)?;
            let v = gh.notif_list().map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_notifs)
        }
        "actions" | "run" | "runs" => {
            let limit = match take_opt(&mut args, "--limit") {
                Some(v) => parse_u32(&v, "--limit")?,
                None => 20,
            };
            expect_empty(&args)?;
            let v = gh.run_list(&dir, limit).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_runs)
        }
        "release" | "releases" => {
            let limit = match take_opt(&mut args, "--limit") {
                Some(v) => parse_u32(&v, "--limit")?,
                None => 20,
            };
            expect_empty(&args)?;
            let v = gh
                .release_list(&dir, limit)
                .map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_releases)
        }
        "repo" => {
            expect_empty(&args)?;
            let v = gh.repo_view(&dir).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_repo)
        }
        "open" => {
            let kind = args.first().cloned().unwrap_or_default();
            let n = args.get(1).cloned().unwrap_or_default();
            if !matches!(kind.as_str(), "pr" | "issue" | "pull") || n.is_empty() {
                return Err(CliError::Usage(
                    "usage: cli-github open <pr|issue> <number>".into(),
                ));
            }
            let kind = if kind == "pull" { "pr" } else { kind.as_str() };
            let num = parse_u64(&n, "number")?;
            gh.open_web(&dir, kind, num)
                .map_err(|e| fail(e.to_string()))?;
            println!("opened {kind} #{num} in browser");
            Ok(())
        }
        "status" => {
            expect_empty(&args)?;
            let mut probe = use_case();
            probe.probe(&dir);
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
        "help" | "--help" | "-h" => Err(CliError::Usage(String::new())),
        other => Err(CliError::Usage(format!("unknown subcommand '{other}'"))),
    }
}

fn expect_empty(args: &[String]) -> CliResult<()> {
    if args.is_empty() {
        Ok(())
    } else {
        Err(CliError::Usage(format!(
            "unexpected argument '{}'",
            args[0]
        )))
    }
}

fn pr_cmd(
    gh: &GithubUseCase<crate::adapters::github::Gh>,
    dir: &PathBuf,
    args: &mut Vec<String>,
    cli: &Cli,
) -> CliResult<()> {
    match args.first().map(String::as_str) {
        Some("list") | None => {
            args.drain(..1.min(args.len()));
            let (state, limit) = list_opts(args)?;
            expect_empty(args)?;
            let v = gh
                .pr_list(dir, &state, limit)
                .map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_prs)
        }
        Some("view") => {
            args.remove(0);
            let n = args
                .first()
                .cloned()
                .ok_or_else(|| CliError::Usage("usage: cli-github pr view <number>".into()))?;
            let num = parse_u64(&n, "number")?;
            args.remove(0);
            expect_empty(args)?;
            let v = gh.pr_view(dir, num).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_pr)
        }
        Some(other) => Err(CliError::Usage(format!("unknown pr subcommand '{other}'"))),
    }
}

fn issue_cmd(
    gh: &GithubUseCase<crate::adapters::github::Gh>,
    dir: &PathBuf,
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
            let n = args
                .first()
                .cloned()
                .ok_or_else(|| CliError::Usage("usage: cli-github issue view <number>".into()))?;
            let num = parse_u64(&n, "number")?;
            args.remove(0);
            expect_empty(args)?;
            let v = gh.issue_view(dir, num).map_err(|e| fail(e.to_string()))?;
            emit(cli, &v, format_issue)
        }
        Some(other) => Err(CliError::Usage(format!(
            "unknown issue subcommand '{other}'"
        ))),
    }
}
