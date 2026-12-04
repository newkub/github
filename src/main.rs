//! `cli-github` — dual-mode entry point.
//! No args → interactive ratatui TUI; `<subcommand>` → non-interactive CLI.

use cli_github::cli;
use cli_github::presentation::tui;

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // No subcommand (or an explicit `tui`) → interactive mode.
    if !has_subcommand(&args) || args.first().map(String::as_str) == Some("tui") {
        // Apply --data-dir before the settings adapter loads.
        apply_data_dir(&args);
        return match tui::run() {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e}");
                std::process::ExitCode::FAILURE
            }
        };
    }
    cli::run()
}

/// True when argv contains anything other than `--data-dir` options.
fn has_subcommand(args: &[String]) -> bool {
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--data-dir" => i += 2, // flag + value
            s if s.starts_with("--data-dir=") => i += 1,
            _ => return true,
        }
    }
    false
}

/// Pull `--data-dir` out of argv and register it with `paths`.
fn apply_data_dir(args: &[String]) {
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--data-dir" {
            if let Some(p) = args.get(i + 1) {
                cli_github::application::paths::set_data_dir(p.into());
                return;
            }
        } else if let Some(p) = args[i].strip_prefix("--data-dir=") {
            cli_github::application::paths::set_data_dir(p.into());
            return;
        }
        i += 1;
    }
}
