//! Tiny file cache for `gh` list endpoints — `~/cli-github/cache/*.json`
//! with a TTL. Keyed by a hash of the fetch arguments; entries older than
//! the TTL are refetched.

use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::application::paths;
use crate::shared::kernel::Result;

/// Cache TTL for list endpoints.
const TTL: Duration = Duration::from_secs(60);

/// FNV-1a hash → stable cache filename.
fn key_hash(key: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in key.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn cache_path(key: &str) -> PathBuf {
    paths::data_dir().join("cache").join(format!("{}.json", key_hash(key)))
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Return cached `data` when fresh; otherwise run `fetch`, store the
/// result, and return it. Fetch errors are propagated (never cached).
pub(crate) fn cached(key: &str, fetch: impl FnOnce() -> Result<Value>) -> Result<Value> {
    let path = cache_path(key);
    if let Ok(raw) = std::fs::read_to_string(&path) {
        if let Ok(entry) = serde_json::from_str::<Value>(&raw) {
            let fresh = entry
                .get("fetched_at")
                .and_then(Value::as_u64)
                .map(|t| now_secs().saturating_sub(t) < TTL.as_secs())
                .unwrap_or(false);
            if fresh {
                if let Some(data) = entry.get("data") {
                    return Ok(data.clone());
                }
            }
        }
    }
    let data = fetch()?;
    let entry = json!({ "fetched_at": now_secs(), "data": data });
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&path, serde_json::to_string(&entry).unwrap_or_default());
    Ok(data)
}
