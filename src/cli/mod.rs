//! Non-interactive CLI mode — `github <sub> …` prints text or `--json`.
//! Every subcommand routes through the `GithubUseCase` port (never adapters
//! directly), same as the TUI. Handlers live in `commands.rs`; output
//! formatters in `fmt.rs`.

use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::Value;

mod commands;
mod fmt;
mod write_cmds;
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

/// GitHub use-case type used by all command handlers.
pub(crate) type GhUc = GithubUseCase<crate::adapters::github::Gh>;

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
pub(crate) enum CliError {
    /// Bad invocation — print usage, exit 2.
    Usage(String),
    /// Runtime failure — print error, exit 1.
    Failed(String),
}

pub(crate) type CliResult<T> = std::result::Result<T, CliError>;

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CliError::Usage(m) | CliError::Failed(m) => f.write_str(m),
        }
    }
}

pub(crate) fn fail(msg: impl Into<String>) -> CliError {
    CliError::Failed(msg.into())
}

/// Remove `--flag` (first occurrence); returns whether it was present.
pub(crate) fn take_flag(args: &mut Vec<String>, flag: &str) -> bool {
    if let Some(i) = args.iter().position(|a| a == flag) {
        args.remove(i);
        true
    } else {
        false
    }
}

/// Pop a `--name <value>` or `--name=<value>` option.
pub(crate) fn take_opt(args: &mut Vec<String>, name: &str) -> Option<String> {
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

pub(crate) fn parse_u64(s: &str, what: &str) -> CliResult<u64> {
    s.parse::<u64>()
        .map_err(|_| CliError::Usage(format!("invalid {what}: '{s}'")))
}

pub(crate) fn parse_u32(s: &str, what: &str) -> CliResult<u32> {
    s.parse::<u32>()
        .map_err(|_| CliError::Usage(format!("invalid {what}: '{s}'")))
}

/// First positional arg as u64.
pub(crate) fn num_arg(args: &mut Vec<String>, usage: &str) -> CliResult<u64> {
    let n = args
        .first()
        .cloned()
        .ok_or_else(|| CliError::Usage(usage.into()))?;
    let num = parse_u64(&n, "number")?;
    args.remove(0);
    Ok(num)
}

/// `--body`/`-b` option.
pub(crate) fn take_body(args: &mut Vec<String>) -> Option<String> {
    take_opt(args, "--body").or_else(|| take_opt(args, "-b"))
}

/// Require `-y`/`--yes` for destructive ops (non-tty: no prompt).
pub(crate) fn require_yes(args: &mut Vec<String>, what: &str) -> CliResult<()> {
    if take_flag(args, "-y") || take_flag(args, "--yes") {
        Ok(())
    } else {
        Err(CliError::Usage(format!(
            "{what} is destructive — pass -y/--yes to confirm"
        )))
    }
}

/// Shared `--watch`/`--interval` option parsing (default 10s).
pub(crate) fn watch_opts(args: &mut Vec<String>) -> CliResult<(bool, u64)> {
    let watch = take_flag(args, "--watch");
    let interval = take_opt(args, "--interval")
        .map(|v| parse_u32(&v, "--interval").map(u64::from))
        .transpose()?
        .unwrap_or(10);
    if interval == 0 {
        return Err(CliError::Usage("--interval must be > 0".into()));
    }
    Ok((watch, interval))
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
pub(crate) fn list_opts(args: &mut Vec<String>) -> CliResult<(String, u32)> {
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
pub(crate) fn use_case() -> GhUc {
    GithubUseCase::new(crate::adapters::github::Gh::default())
}

/// Emit `value`: pretty JSON when `--json`, else the text formatter.
pub(crate) fn emit(
    cli: &Cli,
    value: &Value,
    text: impl FnOnce(&Value) -> String,
) -> CliResult<()> {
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

pub(crate) fn expect_empty(args: &[String]) -> CliResult<()> {
    if args.is_empty() {
        Ok(())
    } else {
        Err(CliError::Usage(format!(
            "unexpected argument '{}'",
            args[0]
        )))
    }
}

fn dispatch(cli: &Cli) -> CliResult<()> {
    let mut args = cli.args.clone();
    let Some(cmd) = args.first().cloned() else {
        // No subcommand → interactive TUI is handled by main.rs before us;
        // reaching here means `github` was invoked through the lib path.
        return Err(CliError::Usage("missing subcommand".into()));
    };
    args.remove(0);

    let gh = use_case();
    let dir = repo_dir(&mut args)?;

    match cmd.as_str() {
        "pr" | "prs" => commands::pr_cmd(&gh, &dir, &mut args, cli),
        "issue" | "issues" => commands::issue_cmd(&gh, &dir, &mut args, cli),
        "comment" => write_cmds::comment_cmd(&gh, &dir, &mut args, cli),
        "review" => write_cmds::review_cmd(&gh, &dir, &mut args, cli),
        "search" => write_cmds::search_cmd(&gh, &dir, &mut args, cli),
        "repo" | "repos" => write_cmds::repo_cmd(&gh, &dir, &mut args, cli),
        "notif" | "notifications" => commands::notif_cmd(&gh, &mut args, cli),
        "actions" | "run" | "runs" => commands::actions_cmd(&gh, &dir, &mut args, cli),
        "release" | "releases" => commands::release_cmd(&gh, &dir, &mut args, cli),
        "open" => commands::open_cmd(&gh, &dir, args.as_slice(), cli),
        "status" => commands::status_cmd(&dir, cli),
        "mcp" => crate::mcp::serve().map_err(CliError::Failed),
        "help" | "--help" | "-h" => Err(CliError::Usage(String::new())),
        other => Err(CliError::Usage(format!("unknown subcommand '{other}'"))),
    }
}
