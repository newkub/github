//! # `github`
//!
//! Standalone GitHub CLI/TUI — `gh` CLI backed pull requests, issues,
//! notifications, actions, releases and repo info. Clean Architecture:
//! `application` (use cases + ports) → `adapters` (gh CLI, settings) →
//! `presentation` (ratatui TUI + non-interactive CLI).

pub mod adapters;
pub mod application;
pub mod cli;
pub mod mcp;
pub mod presentation;
pub mod shared;
