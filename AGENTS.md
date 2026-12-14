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
- Path deps resolve to `../../packages/rs-lib-*` inside the platform
  checkout — a standalone clone cannot build. `src/mcp/` is the MCP
  stdio server (`github mcp`, JSON-RPC 2.0 over stdio).

## Expected Outcome

- `cargo test` green inside the platform checkout.
