---
name: github-cli
description: Wrikka github — GitHub CLI/TUI (gh-backed PRs, issues, search, notifications, actions, releases), dual-mode ratatui TUI + CLI
related:
  - follow-agents-md
  - follow-monorepo
---

# AGENTS.md — apps/github

## Goal

Standalone GitHub CLI/TUI — `gh`-backed PRs, issues, search,
notifications, actions and releases; dual-mode ratatui TUI + CLI,
clean architecture. See `README.md` for the full surface.

## Scope

- Standalone crate: own `Cargo.toml` + `Cargo.lock` — NOT a bun/moon
  workspace and NOT part of the root cargo workspace.
- Entry points: `src/lib.rs` + `src/main.rs`.

## Rules

- Keep the clean-architecture layering; `domain/` stays pure.
- Known gap (deps audit, `.agents/reports/deps-audit.md`):
  `ratatui-ui = { path = "../packages/packages/rs-lib-ratatui-ui" }`
  resolves to a path that does not exist — the crate cannot build
  until the rs-lib sources land or the dep is removed.

## Expected Outcome

- `cargo test` green once the broken path dep above is resolved.
