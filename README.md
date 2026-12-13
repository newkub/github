# cli-github

A GitHub CLI/TUI — `gh`-backed PRs, issues, search, notifications, actions, and releases, dual-mode ratatui TUI + CLI, clean architecture.

[API References](#api-references) · [Development](#development) · [License](#license)

## Introduction

GitHub from the terminal — review PRs, triage issues, watch CI — interactively or scripted.

`cli-github` shells out to the `gh` CLI through adapter ports, adding a ratatui TUI (no args → interactive), `--json` output on every command, watch modes, and a local state dir for settings/cache. Requires `gh` installed and authenticated.

## Features

The capability set of the crate.

| Feature | Description | Concept | Principle |
|---|---|---|---|
| Pull Requests | `pr list/view/create/checkout/diff/checks/merge/close` | `gh pr` passthrough + write cmds | Full PR lifecycle |
| Issues | `issue list/view/create/close`, `comment`, `review` | `gh issue` + review surface | Triage without leaving the terminal |
| Search | `search <query> --type prs/issues/code/repos` | `gh search` | One query surface |
| Notifications & Actions | `notif list [--watch]`, `actions` workflow runs | watch/interval polling | Ambient CI awareness |
| Releases & Repos | `release list`, `repo view/create/clone` | `gh release`/`gh repo` | Release and repo ops |
| Dual Mode | No args/`tui` → ratatui TUI; subcommands → text/`--json` | `cli::run` dispatch | Same core, two surfaces |
| Clean Architecture | `domain → application → adapters → presentation` | `GitHubOps` ports, `gh`/`github`/`cache` adapters | `gh` swappable for API |

## How it Works

`cli::run` matches the subcommand and builds `gh` argv; `GitHubUseCase` executes through port adapters (`gh` CLI, `github` API/JSON, `cache`, `settings`); write commands add `-y` confirmation gates.

```text
argv ──► cli::run ──► commands/write_cmds ──► GitHubUseCase
                                              │ ports
                          ┌───────────────────┼───────────────────┐
                          ▼                   ▼                   ▼
                     adapters::gh        adapters::github    adapters::cache/settings
                     (gh CLI subprocess)  (API/JSON)          (state dir)
data dir: settings/cache   (CLI_GITHUB_HOME, default ~/cli-github)
```

## Get Started

Prerequisites — Rust 1.70+ (`rustup`), `gh` CLI installed and authenticated (`gh auth status`); verify with `cargo --version`.

```bash
git clone https://github.com/wrikka/cli-github && cd cli-github
cargo build --release
./target/release/cli-github status
```

Expected: `gh` auth/repo status printed for the current directory.

## Usage

Subcommands for scripting; no command (or `tui`) for the interactive dashboard.

### TUI

```bash
cli-github          # interactive dashboard
cli-github tui      # explicit
```

### CLI

```bash
cli-github pr list [--state open|closed|all] [--limit N] [--watch] [--interval S]
cli-github pr view <number>
cli-github pr create --title <t> [--body <b>] [--draft] [--base <branch>]
cli-github pr checkout|diff|checks <number>     # diff accepts --patch
cli-github pr merge <number> [--squash|--merge|--rebase] -y
cli-github pr close <number> -y
cli-github issue list [--state open|closed|all] [--limit N]
cli-github issue view|create --title <t> [--body <b>]   # create needs --title
cli-github issue close <number> -y
cli-github comment <number> -b <body> [--issue]
cli-github review <number> [--approve|--request-changes|--comment] [-b <body>]
cli-github search <query...> [--type prs|issues|code|repos] [--limit N]
cli-github notif list [--watch] [--interval S]
cli-github actions [--limit N] [--watch] [--interval S]
cli-github release list [--limit N]
cli-github repo [view] | repo create <name> [--private|--public] | repo clone <name>
cli-github open <pr|issue> <number>            # open in browser
cli-github status                              # gh auth/repo status
```

## Configuration

Global flags and the state dir.

| Variable / file | Required | Purpose |
|---|---|---|
| `--data-dir <path>` / `CLI_GITHUB_HOME` | no | State dir (default `~/cli-github`) |
| `--dir <path>` | no | Repo dir for `gh` commands (default cwd) |
| `-y` / `--yes` | no | Confirm destructive ops (merge/close) |
| `--json` / `-j` | no | Machine-readable output (global) |
| `<data>/` settings + cache | no | Persisted settings and response cache |
| `gh auth` | yes | GitHub credentials — managed by `gh`, not this tool |

## For Agents

Agent-facing contract for contributors.

- `src/application/ports.rs` — port traits adapters implement
- `src/cli/fmt.rs` `USAGE` — canonical command surface
- `src/adapters/gh.rs` — the `gh` subprocess adapter
- All read commands support `--json` — safe for agent scripting; writes need `-y`

## API References

Subcommands and flags.

### `cli-github <command>`

| API | Option | Description |
|---|---|---|
| `cli-github <command>` | `--` | `pr`, `issue`, `comment`, `review`, `search`, `notif`, `actions`, `release`, `repo`, `open`, `status`, `tui`, `help` |
| | `--data-dir <path>` | State dir (env `CLI_GITHUB_HOME`, default `~/cli-github`) |
| | `--dir <path>` | Repo dir for `gh` commands (default cwd) |
| | `--json` / `-j` | Machine-readable output (global) |
| | `-y` / `--yes` | Confirm destructive ops (global) |
| | `pr list` | `--state open/closed/all`, `--limit N`, `--watch`, `--interval S` |
| | `pr view/create/checkout/diff/checks/merge/close` | PR lifecycle; `create` takes `--title`/`--body`/`--draft`/`--base`; `merge` takes `--squash`/`--merge`/`--rebase` |
| | `issue list/view/create/close` | Issue lifecycle; `create` takes `--title`/`--body` |
| | `comment <n>` | `-b <body>`, `--issue` to target an issue |
| | `review <n>` | `--approve`/`--request-changes`/`--comment`, `-b <body>` |
| | `search <query>` | `--type prs/issues/code/repos`, `--limit N` |
| | `notif list` / `actions` | `--watch`, `--interval S`, `--limit N` |
| | `release list` | `--limit N` |
| | `repo` | Bare = view; `create <name> [--private/--public]`; `clone <name>` |
| | `open <pr/issue> <n>` | Open in browser |
| | `status` | `gh` auth/repo status |

## Resources

Documentation and project files.

- `Cargo.toml` — crate metadata and dependencies
- `src/cli/fmt.rs` — `USAGE` text (canonical command surface)
- `src/adapters/gh.rs` — `gh` subprocess adapter
- [cli-git](https://github.com/wrikka/cli-git) — sibling git dashboard

## Development

```bash
git clone https://github.com/wrikka/cli-github && cd cli-github
cargo check
cargo test
cargo clippy --all-targets
cargo run            # TUI (needs gh auth)
cargo run -- status  # CLI
```

| Task | Command |
|---|---|
| Check | `cargo check` |
| Tests | `cargo test` |
| Lint | `cargo clippy --all-targets` |
| Run TUI | `cargo run` |
| Run CLI | `cargo run -- <cmd>` |

## License

MIT — declared in `Cargo.toml` (`license = "MIT"`).
