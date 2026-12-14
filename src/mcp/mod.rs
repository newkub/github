//! MCP server — JSON-RPC 2.0 over stdio (newline-delimited messages).
//!
//! Same transport shape as `apps/files`' MCP server. GitHub operations
//! shell out through the same `GithubUseCase`/`Gh` adapter the CLI
//! uses — auth is whatever `gh` is configured for.

use std::io::{BufRead, Write};
use std::path::PathBuf;

use serde_json::{json, Value};

use crate::adapters::github::Gh;
use crate::application::github::GithubUseCase;

const PROTOCOL_VERSION: &str = "2024-11-05";

/// Serve MCP on stdin/stdout until EOF. Blocking; returns on stdin close.
pub fn serve() -> std::result::Result<(), String> {
	let stdin = std::io::stdin();
	let mut out = std::io::stdout().lock();
	for line in stdin.lock().lines() {
		let line = line.map_err(|e| format!("stdin: {e}"))?;
		let line = line.trim();
		if line.is_empty() {
			continue;
		}
		match serde_json::from_str::<Value>(line) {
			Ok(req) => handle(&req, &mut out),
			Err(e) => respond_err(&mut out, Value::Null, -32700, &format!("parse error: {e}")),
		}
	}
	Ok(())
}

fn handle(req: &Value, out: &mut impl Write) {
	let id = req.get("id").cloned();
	let method = req.get("method").and_then(Value::as_str).unwrap_or("");
	let Some(id) = id else { return };

	let result = match method {
		"initialize" => Ok(json!({
			"protocolVersion": PROTOCOL_VERSION,
			"capabilities": { "tools": {} },
			"serverInfo": { "name": "github", "version": env!("CARGO_PKG_VERSION") },
		})),
		"ping" => Ok(json!({})),
		"tools/list" => Ok(json!({ "tools": tools() })),
		"tools/call" => {
			let params = req.get("params").cloned().unwrap_or(Value::Null);
			call_tool(&params)
		}
		_ => {
			respond_err(out, id, -32601, &format!("method not found: {method}"));
			return;
		}
	};
	match result {
		Ok(v) => respond_ok(out, id, v),
		Err(e) => respond_err(out, id, -32602, &e),
	}
}

fn respond_ok(out: &mut impl Write, id: Value, result: Value) {
	let msg = json!({ "jsonrpc": "2.0", "id": id, "result": result });
	let _ = writeln!(out, "{msg}");
	let _ = out.flush();
}

fn respond_err(out: &mut impl Write, id: Value, code: i64, message: &str) {
	let msg = json!({
		"jsonrpc": "2.0",
		"id": id,
		"error": { "code": code, "message": message },
	});
	let _ = writeln!(out, "{msg}");
	let _ = out.flush();
}

fn str_arg<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
	args.get(key)
		.and_then(Value::as_str)
		.ok_or_else(|| format!("missing argument '{key}'"))
}

fn opt_str<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
	args.get(key).and_then(Value::as_str)
}

fn dir_arg(args: &Value) -> Result<PathBuf, String> {
	match opt_str(args, "path") {
		Some(s) => Ok(PathBuf::from(s)),
		None => std::env::current_dir().map_err(|e| e.to_string()),
	}
}

fn u64_arg(args: &Value, key: &str) -> u64 {
	args.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn u32_arg(args: &Value, key: &str, default: u32) -> u32 {
	args.get(key).and_then(Value::as_u64).unwrap_or(default as u64) as u32
}

fn tool_result(v: Value) -> Value {
	json!({
		"content": [{ "type": "text", "text": v.to_string() }],
	})
}

fn call_tool(params: &Value) -> std::result::Result<Value, String> {
	let name = params
		.get("name")
		.and_then(Value::as_str)
		.ok_or_else(|| "missing tool name".to_string())?;
	let args = params.get("arguments").cloned().unwrap_or(json!({}));
	let mut uc = GithubUseCase::new(Gh::default());

	let value = match name {
		"gh_repo_view" => {
			let dir = dir_arg(&args)?;
			uc.probe(&dir);
			uc.repo_view(&dir).map_err(|e| e.to_string())?
		}
		"gh_pr_list" => {
			let dir = dir_arg(&args)?;
			uc.probe(&dir);
			let state = opt_str(&args, "state").unwrap_or("open");
			uc.pr_list(&dir, state, u32_arg(&args, "limit", 30))
				.map_err(|e| e.to_string())?
		}
		"gh_pr_view" => {
			let dir = dir_arg(&args)?;
			uc.probe(&dir);
			uc.pr_view(&dir, u64_arg(&args, "number"))
				.map_err(|e| e.to_string())?
		}
		"gh_issue_list" => {
			let dir = dir_arg(&args)?;
			uc.probe(&dir);
			let state = opt_str(&args, "state").unwrap_or("open");
			uc.issue_list(&dir, state, u32_arg(&args, "limit", 30))
				.map_err(|e| e.to_string())?
		}
		"gh_notif_list" => uc.notif_list().map_err(|e| e.to_string())?,
		"gh_run_list" => {
			let dir = dir_arg(&args)?;
			uc.probe(&dir);
			uc.run_list(&dir, u32_arg(&args, "limit", 20))
				.map_err(|e| e.to_string())?
		}
		"gh_release_list" => {
			let dir = dir_arg(&args)?;
			uc.probe(&dir);
			uc.release_list(&dir, u32_arg(&args, "limit", 20))
				.map_err(|e| e.to_string())?
		}
		_ => return Err(format!("unknown tool: {name}")),
	};
	Ok(tool_result(value))
}

fn tools() -> Vec<Value> {
	vec![
		json!({"name":"gh_repo_view","description":"Repo metadata via gh","inputSchema":{"type":"object","properties":{"path":{"type":"string","description":"Repo path (default cwd)"}}}}),
		json!({"name":"gh_pr_list","description":"List pull requests","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"state":{"type":"string","enum":["open","closed","all"]},"limit":{"type":"integer"}}}}),
		json!({"name":"gh_pr_view","description":"View one pull request","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"number":{"type":"integer"}},"required":["number"]}}),
		json!({"name":"gh_issue_list","description":"List issues","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"state":{"type":"string"},"limit":{"type":"integer"}}}}),
		json!({"name":"gh_notif_list","description":"List GitHub notifications","inputSchema":{"type":"object","properties":{}}}),
		json!({"name":"gh_run_list","description":"List workflow runs","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"limit":{"type":"integer"}}}}),
		json!({"name":"gh_release_list","description":"List releases","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"limit":{"type":"integer"}}}}),
	]
}
