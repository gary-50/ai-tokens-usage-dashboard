use std::collections::HashMap;
use std::fs;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use rusqlite::{Connection, OpenFlags};

use crate::types::{CodexModelCacheEntry, CodexThread};

const SCAN_VERSION: u32 = 2;

static STATE_DB_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^state_(\d+)\.sqlite$").expect("valid state sqlite regex"));
static MODEL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""model"\s*:\s*"([^"]+)""#).expect("valid model regex"));
static TOKEN_USAGE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#""total_token_usage"\s*:\s*\{[^}]*\}"#).expect("valid token usage regex")
});

// ---------------------------------------------------------------------------
// Find Codex database path
// ---------------------------------------------------------------------------

/// Locate the Codex SQLite database under `~/.codex/`.
///
/// Prefers `state_5.sqlite`. Falls back to scanning for `state_N.sqlite` files
/// and picking the one with the highest N (ties broken by most recent mtime).
pub fn find_codex_db_path() -> Option<PathBuf> {
    let home = dirs::home_dir()?;
    let codex_dir = home.join(".codex");

    let preferred = codex_dir.join("state_5.sqlite");
    if preferred.exists() {
        return Some(preferred);
    }
    if !codex_dir.exists() {
        return None;
    }

    let mut candidates: Vec<(i64, f64, PathBuf)> = Vec::new();

    let entries = fs::read_dir(&codex_dir).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if let Some(caps) = STATE_DB_RE.captures(&name_str) {
            let num: i64 = caps[1].parse().unwrap_or(-1);
            let full = codex_dir.join(&*name_str);
            if let Ok(meta) = fs::metadata(&full) {
                let mtime_ms = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs_f64() * 1000.0)
                    .unwrap_or(0.0);
                candidates.push((num, mtime_ms, full));
            }
        }
    }

    if candidates.is_empty() {
        return None;
    }

    candidates.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal))
    });

    Some(candidates.into_iter().next()?.2)
}

// ---------------------------------------------------------------------------
// Read Codex threads from SQLite
// ---------------------------------------------------------------------------

/// Read all thread rows from the Codex SQLite database using `rusqlite`.
///
/// Returns `None` if no database is found or if the query fails.
pub fn read_codex_sqlite() -> (Option<Vec<CodexThread>>, Vec<String>) {
    let mut warnings = Vec::new();
    let db_path = match find_codex_db_path() {
        Some(p) => p,
        None => return (None, warnings),
    };

    let conn = match Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY) {
        Ok(c) => c,
        Err(e) => {
            warnings.push(format!("Failed to open Codex database: {e}"));
            return (None, warnings);
        }
    };

    let mut stmt = match conn
        .prepare(
            "SELECT date(created_at, 'unixepoch', 'localtime') as d, \
                    strftime('%H', created_at, 'unixepoch', 'localtime') as h, \
                    rollout_path, \
                    tokens_used \
             FROM threads ORDER BY created_at",
        ) {
        Ok(s) => s,
        Err(e) => {
            warnings.push(format!("Failed to query Codex threads: {e}"));
            return (None, warnings);
        }
    };

    let rows = match stmt
        .query_map([], |row| {
            Ok(CodexThread {
                date: row.get::<_, String>(0).unwrap_or_default(),
                hour: row.get::<_, String>(1).unwrap_or_default(),
                rollout_path: row.get::<_, String>(2).unwrap_or_default(),
                tokens_used: row.get::<_, i64>(3).unwrap_or(0) as u64,
            })
        }) {
        Ok(r) => r,
        Err(e) => {
            warnings.push(format!("Failed to read Codex threads: {e}"));
            return (None, warnings);
        }
    };

    let threads: Vec<CodexThread> = rows.filter_map(|r| r.ok()).collect();
    (Some(threads), warnings)
}

// ---------------------------------------------------------------------------
// Extract model names + token breakdown from session files (with cache)
// ---------------------------------------------------------------------------

/// Extract model names and token breakdowns from Codex session/rollout files.
///
/// Reads/writes a JSON cache file (`usage-dashboard.codex-model-cache.json`)
/// in `cache_dir` (or the app cache directory if `None`). For each thread's
/// `rollout_path`, the session file is scanned for the first non-"unknown"
/// `"model":"..."` value and the last `"total_token_usage":{...}` block.
pub fn extract_model_cache(
    threads: &[CodexThread],
    cache_dir: Option<&str>,
) -> (HashMap<String, CodexModelCacheEntry>, Vec<String>) {
    let mut warnings = Vec::new();
    if threads.is_empty() {
        return (HashMap::new(), warnings);
    }

    let home = dirs::home_dir().unwrap_or_default();
    let base = cache_dir
        .map(PathBuf::from)
        .unwrap_or_else(app_cache_dir);
    let _ = fs::create_dir_all(&base);
    let cache_file = base.join("usage-dashboard.codex-model-cache.json");

    let mut cache: HashMap<String, CodexModelCacheEntry> = load_cache_from_file(&cache_file);
    let mut updated = false;
    let mut scan_failures: u64 = 0;

    for thread in threads {
        let rollout_path = &thread.rollout_path;
        if rollout_path.is_empty() {
            continue;
        }

        let full_path = resolve_rollout_path(rollout_path, &home);
        let existing = cache.get(rollout_path).cloned();

        if !full_path.exists() {
            if existing.is_none() {
                cache.insert(
                    rollout_path.clone(),
                    CodexModelCacheEntry {
                        model: "unknown".to_string(),
                        ..Default::default()
                    },
                );
                updated = true;
            }
            continue;
        }

        let meta = match fs::metadata(&full_path) {
            Ok(meta) => meta,
            Err(_) => {
                if existing.is_none() {
                    cache.insert(
                        rollout_path.clone(),
                        CodexModelCacheEntry {
                            model: "unknown".to_string(),
                            ..Default::default()
                        },
                    );
                    updated = true;
                }
                continue;
            }
        };

        let mtime_ms = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs_f64() * 1000.0)
            .unwrap_or(0.0);
        let size = meta.len();

        if let Some(ref entry) = existing {
            if !entry.model.is_empty()
                && entry.scan_version == SCAN_VERSION
                && (entry.mtime_ms - mtime_ms).abs() < 1.0
                && entry.size == size
            {
                continue;
            }
        }

        match scan_session_file(&full_path) {
            Some((model, breakdown)) => {
                let mut entry = CodexModelCacheEntry {
                    model,
                    mtime_ms,
                    size,
                    scan_version: SCAN_VERSION,
                    input: None,
                    cached: None,
                    output: None,
                    reasoning: None,
                };

                if let Some(breakdown) = breakdown {
                    entry.input = Some(breakdown.input);
                    entry.cached = Some(breakdown.cached);
                    entry.output = Some(breakdown.output);
                    entry.reasoning = Some(breakdown.reasoning);
                }

                cache.insert(rollout_path.clone(), entry);
                updated = true;
            }
            None => {
                scan_failures += 1;
                let fallback_model = existing
                    .as_ref()
                    .map(|entry| entry.model.clone())
                    .unwrap_or_else(|| "unknown".to_string());
                cache.insert(
                    rollout_path.clone(),
                    CodexModelCacheEntry {
                        model: fallback_model,
                        scan_version: SCAN_VERSION,
                        ..Default::default()
                    },
                );
                updated = true;
            }
        }
    }

    if updated {
        let _ = save_cache_to_file(&cache, &cache_file);
    }

    if scan_failures > 0 {
        warnings.push(format!("{scan_failures} Codex session files could not be scanned"));
    }

    (cache, warnings)
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn app_cache_dir() -> PathBuf {
    dirs::cache_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("usage-dashboard")
}

/// Resolve a rollout_path to an absolute path.
/// If the path is already absolute (starts with `/` or contains `:`), use it as-is.
/// Otherwise, prepend `~/.codex/`.
fn resolve_rollout_path(rp: &str, home: &Path) -> PathBuf {
    if rp.starts_with('/') || rp.contains(':') {
        PathBuf::from(rp)
    } else {
        home.join(".codex").join(rp)
    }
}

/// Token breakdown extracted from a session file.
#[derive(Debug, Clone)]
pub struct TokenBreakdown {
    input: u64,
    cached: u64,
    output: u64,
    reasoning: u64,
}

fn scan_session_file(path: &Path) -> Option<(String, Option<TokenBreakdown>)> {
    let file = File::open(path).ok()?;
    let reader = BufReader::new(file);

    let mut first_non_unknown: Option<String> = None;
    let mut last_model: Option<String> = None;
    let mut last_usage_match: Option<String> = None;

    for line in reader.lines() {
        let line = line.ok()?;

        if line.contains("\"model\"") {
            for captures in MODEL_RE.captures_iter(&line) {
                let value = captures[1].to_string();
                last_model = Some(value.clone());
                if value != "unknown" && first_non_unknown.is_none() {
                    first_non_unknown = Some(value);
                }
            }
        }

        if line.contains("\"total_token_usage\"") {
            for matched in TOKEN_USAGE_RE.find_iter(&line) {
                last_usage_match = Some(matched.as_str().to_string());
            }
        }
    }

    if first_non_unknown.is_some() && last_usage_match.is_some() {
        let model = first_non_unknown
            .or(last_model)
            .unwrap_or_else(|| "unknown".to_string());
        let breakdown = last_usage_match
            .as_deref()
            .and_then(parse_token_breakdown_match);
        return Some((model, breakdown));
    }

    let content = fs::read_to_string(path).ok()?;
    Some((
        extract_model_from_content(&content),
        extract_token_breakdown_from_content(&content),
    ))
}

fn parse_token_breakdown_match(usage_str: &str) -> Option<TokenBreakdown> {
    let json_str = format!("{{{usage_str}}}");
    let parsed: serde_json::Value = serde_json::from_str(&json_str).ok()?;
    let usage = parsed.get("total_token_usage")?;

    Some(TokenBreakdown {
        input: usage
            .get("input_tokens")
            .and_then(|v| v.as_u64())
            .unwrap_or(0),
        cached: usage
            .get("cached_input_tokens")
            .and_then(|v| v.as_u64())
            .unwrap_or(0),
        output: usage
            .get("output_tokens")
            .and_then(|v| v.as_u64())
            .unwrap_or(0),
        reasoning: usage
            .get("reasoning_output_tokens")
            .and_then(|v| v.as_u64())
            .unwrap_or(0),
    })
}

/// Extract the first non-"unknown" model string from file content.
///
/// Searches for `"model" : "..."` patterns and returns the first value
/// that is not `"unknown"`. Falls back to the last match, or `"unknown"`.
pub fn extract_model_from_content(content: &str) -> String {
    let mut last_match: Option<String> = None;
    for captures in MODEL_RE.captures_iter(content) {
        let value = captures[1].to_string();
        last_match = Some(value.clone());
        if value != "unknown" {
            return value;
        }
    }
    last_match.unwrap_or_else(|| "unknown".to_string())
}

/// Extract token breakdown from the last `"total_token_usage":{...}` block.
pub fn extract_token_breakdown_from_content(content: &str) -> Option<TokenBreakdown> {
    let mut last_match: Option<&str> = None;
    for matched in TOKEN_USAGE_RE.find_iter(content) {
        last_match = Some(matched.as_str());
    }
    parse_token_breakdown_match(last_match?)
}

// ---------------------------------------------------------------------------
// Cache serialization (JSON)
// ---------------------------------------------------------------------------

/// Serializable representation of a cache entry on disk (matches JS format).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CacheEntryJson {
    model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    mtime_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scan_version: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    input: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cached: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    output: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning: Option<u64>,
}

impl From<&CodexModelCacheEntry> for CacheEntryJson {
    fn from(entry: &CodexModelCacheEntry) -> Self {
        CacheEntryJson {
            model: entry.model.clone(),
            mtime_ms: if entry.mtime_ms != 0.0 {
                Some(entry.mtime_ms)
            } else {
                None
            },
            size: if entry.size != 0 { Some(entry.size) } else { None },
            scan_version: if entry.scan_version != 0 {
                Some(entry.scan_version)
            } else {
                None
            },
            input: entry.input,
            cached: entry.cached,
            output: entry.output,
            reasoning: entry.reasoning,
        }
    }
}

impl From<CacheEntryJson> for CodexModelCacheEntry {
    fn from(entry: CacheEntryJson) -> Self {
        CodexModelCacheEntry {
            model: entry.model,
            mtime_ms: entry.mtime_ms.unwrap_or(0.0),
            size: entry.size.unwrap_or(0),
            scan_version: entry.scan_version.unwrap_or(0),
            input: entry.input,
            cached: entry.cached,
            output: entry.output,
            reasoning: entry.reasoning,
        }
    }
}

fn load_cache_from_file(path: &Path) -> HashMap<String, CodexModelCacheEntry> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(_) => return HashMap::new(),
    };
    let json_map: HashMap<String, CacheEntryJson> = match serde_json::from_str(&content) {
        Ok(map) => map,
        Err(_) => return HashMap::new(),
    };
    json_map.into_iter().map(|(key, value)| (key, value.into())).collect()
}

fn save_cache_to_file(
    cache: &HashMap<String, CodexModelCacheEntry>,
    path: &Path,
) -> std::io::Result<()> {
    let json_map: HashMap<&String, CacheEntryJson> =
        cache.iter().map(|(key, value)| (key, value.into())).collect();
    let json = serde_json::to_string_pretty(&json_map)?;
    fs::write(path, json)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pricing::{classify_codex_model, codex_model_key, friendly_codex_model};

    #[test]
    fn find_db_path_nonexistent_dir() {
        let result = find_codex_db_path();
        assert!(result.is_none() || result.unwrap().to_string_lossy().contains(".codex"));
    }

    #[test]
    fn extract_model_basic() {
        let content = r#"{"model":"unknown","data":1}
{"model":"gpt-5.1-codex-2025-06-01","response":"hello"}"#;
        let model = extract_model_from_content(content);
        assert_eq!(model, "gpt-5.1-codex-2025-06-01");
    }

    #[test]
    fn extract_model_all_unknown() {
        let content = r#"{"model":"unknown"}
{"model":"unknown"}"#;
        let model = extract_model_from_content(content);
        assert_eq!(model, "unknown");
    }

    #[test]
    fn extract_model_no_match() {
        let content = r#"{"no_model":"here"}"#;
        let model = extract_model_from_content(content);
        assert_eq!(model, "unknown");
    }

    #[test]
    fn extract_token_breakdown_basic() {
        let content = r#"first line
{"total_token_usage":{"input_tokens":1000,"cached_input_tokens":200,"output_tokens":500,"reasoning_output_tokens":100}}
more data
{"total_token_usage":{"input_tokens":2000,"cached_input_tokens":400,"output_tokens":800,"reasoning_output_tokens":150}}"#;
        let breakdown = extract_token_breakdown_from_content(content).unwrap();
        assert_eq!(breakdown.input, 2000);
        assert_eq!(breakdown.cached, 400);
        assert_eq!(breakdown.output, 800);
        assert_eq!(breakdown.reasoning, 150);
    }

    #[test]
    fn extract_token_breakdown_missing() {
        let content = r#"{"model":"gpt-5.1-codex"}"#;
        let breakdown = extract_token_breakdown_from_content(content);
        assert!(breakdown.is_none());
    }

    #[test]
    fn extract_token_breakdown_partial() {
        let content =
            r#"{"total_token_usage":{"input_tokens":500,"output_tokens":200}}"#;
        let breakdown = extract_token_breakdown_from_content(content).unwrap();
        assert_eq!(breakdown.input, 500);
        assert_eq!(breakdown.cached, 0);
        assert_eq!(breakdown.output, 200);
        assert_eq!(breakdown.reasoning, 0);
    }

    #[test]
    fn resolve_relative_path() {
        let home = PathBuf::from("/home/testuser");
        let path = resolve_rollout_path("sessions/abc.jsonl", &home);
        assert_eq!(path, PathBuf::from("/home/testuser/.codex/sessions/abc.jsonl"));
    }

    #[test]
    fn resolve_absolute_unix_path() {
        let home = PathBuf::from("/home/testuser");
        let path = resolve_rollout_path("/tmp/sessions/abc.jsonl", &home);
        assert_eq!(path, PathBuf::from("/tmp/sessions/abc.jsonl"));
    }

    #[test]
    fn resolve_windows_path() {
        let home = PathBuf::from("C:\\Users\\test");
        let path = resolve_rollout_path("C:\\codex\\sessions\\abc.jsonl", &home);
        assert_eq!(path, PathBuf::from("C:\\codex\\sessions\\abc.jsonl"));
    }

    #[test]
    fn codex_model_classification_from_session() {
        let raw = "gpt-5.1-codex-2025-06-01";
        let (key, name) = classify_codex_model(raw);
        assert_eq!(key, "gpt-5.1-codex");
        assert_eq!(name, "GPT-5.1 Codex");
    }

    #[test]
    fn codex_model_key_helper() {
        assert_eq!(codex_model_key("gpt-5.2-codex-latest"), "gpt-5.2-codex");
    }

    #[test]
    fn codex_model_friendly_helper() {
        assert_eq!(friendly_codex_model("o3-2025-04-16"), "o3");
    }

    #[test]
    fn codex_model_unknown_classification() {
        let (key, name) = classify_codex_model("unknown");
        assert_eq!(key, "unknown");
        assert_eq!(name, "Unknown");
    }

    #[test]
    fn cache_roundtrip_json() {
        let tmp = std::env::temp_dir().join("test_codex_cache_roundtrip.json");
        let mut cache = HashMap::new();
        cache.insert(
            "sessions/abc.jsonl".to_string(),
            CodexModelCacheEntry {
                model: "gpt-5.1-codex".to_string(),
                mtime_ms: 1700000000000.0,
                size: 12345,
                scan_version: SCAN_VERSION,
                input: Some(1000),
                cached: Some(200),
                output: Some(500),
                reasoning: Some(100),
            },
        );
        cache.insert(
            "sessions/xyz.jsonl".to_string(),
            CodexModelCacheEntry {
                model: "unknown".to_string(),
                ..Default::default()
            },
        );

        save_cache_to_file(&cache, &tmp).unwrap();
        let loaded = load_cache_from_file(&tmp);

        assert_eq!(loaded.len(), 2);
        let abc = loaded.get("sessions/abc.jsonl").unwrap();
        assert_eq!(abc.model, "gpt-5.1-codex");
        assert_eq!(abc.input, Some(1000));
        assert_eq!(abc.cached, Some(200));
        assert_eq!(abc.output, Some(500));
        assert_eq!(abc.reasoning, Some(100));
        assert_eq!(abc.scan_version, SCAN_VERSION);

        let xyz = loaded.get("sessions/xyz.jsonl").unwrap();
        assert_eq!(xyz.model, "unknown");

        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn extract_model_cache_empty_threads() {
        let (result, warnings) = extract_model_cache(&[], None);
        assert!(result.is_empty());
        assert!(warnings.is_empty());
    }
}
