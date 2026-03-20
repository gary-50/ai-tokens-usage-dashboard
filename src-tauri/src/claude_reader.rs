// src-tauri/src/claude_reader.rs — Read Claude Code usage data (ported from JS)

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDateTime, TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::pricing::{friendly_claude_model, normalize_claude_model};
use crate::types::{ClaudeProjectTokens, ClaudeStats, DailyActivity, ModelUsage};

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

/// Try to read and parse a JSON file; return None on any error.
fn try_read_json(path: &Path) -> Option<Value> {
    let content = fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

fn app_cache_dir() -> PathBuf {
    dirs::cache_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("usage-dashboard")
}

fn write_pretty_json<T: Serialize>(path: &Path, value: &T) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(content) = serde_json::to_string_pretty(value) {
        let _ = fs::write(path, content);
    }
}

/// Parse an ISO 8601 timestamp string (or epoch number) to a local YYYY-MM-DD date.
pub fn ymd_local(ts: &str) -> Option<String> {
    // Try parsing as ISO 8601 datetime string
    // Handle formats like "2025-01-15T10:30:00Z", "2025-01-15T10:30:00.000Z",
    // "2025-01-15T10:30:00+08:00", etc.
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(ts) {
        let local = dt.with_timezone(&Local);
        return Some(local.format("%Y-%m-%d").to_string());
    }

    // Try common ISO 8601 variants without timezone (treat as UTC)
    // e.g. "2025-01-15T10:30:00"
    if let Ok(ndt) = NaiveDateTime::parse_from_str(ts, "%Y-%m-%dT%H:%M:%S") {
        if let Some(local) = Local.from_local_datetime(&ndt).earliest() {
            return Some(local.format("%Y-%m-%d").to_string());
        }
    }
    if let Ok(ndt) = NaiveDateTime::parse_from_str(ts, "%Y-%m-%dT%H:%M:%S%.f") {
        if let Some(local) = Local.from_local_datetime(&ndt).earliest() {
            return Some(local.format("%Y-%m-%d").to_string());
        }
    }

    None
}

/// Format a timestamp (epoch seconds or millis, or ISO string) to YYYY-MM-DD local date.
/// Mirrors the JS `fmtDate(ts)` helper.
fn fmt_date(val: &Value) -> Option<String> {
    match val {
        Value::Number(n) => {
            let ts = if let Some(i) = n.as_i64() {
                i
            } else if let Some(f) = n.as_f64() {
                f as i64
            } else {
                return None;
            };
            // JS: ts > 1e12 ? ts : ts * 1000  (convert seconds to millis)
            let millis = if ts > 1_000_000_000_000 { ts } else { ts * 1000 };
            let secs = millis / 1000;
            let nsecs = ((millis % 1000) * 1_000_000) as u32;
            let dt = Local.timestamp_opt(secs, nsecs).earliest()?;
            Some(dt.format("%Y-%m-%d").to_string())
        }
        Value::String(s) => {
            // Try parsing as number first (the JS version handles numeric strings too)
            if let Ok(n) = s.parse::<i64>() {
                let millis = if n > 1_000_000_000_000 { n } else { n * 1000 };
                let secs = millis / 1000;
                let nsecs = ((millis % 1000) * 1_000_000) as u32;
                let dt = Local.timestamp_opt(secs, nsecs).earliest()?;
                return Some(dt.format("%Y-%m-%d").to_string());
            }
            ymd_local(s)
        }
        _ => None,
    }
}

/// Recursively list all files under `dir` whose path ends with `extension`.
pub fn list_files_recursive(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut results = Vec::new();
    let mut stack = vec![dir.to_path_buf()];

    while let Some(current) = stack.pop() {
        let entries = match fs::read_dir(&current) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.is_file() {
                if let Some(name) = path.to_str() {
                    if name.to_lowercase().ends_with(extension) {
                        results.push(path);
                    }
                }
            }
        }
    }

    results
}

// ---------------------------------------------------------------------------
// Usage record extraction from JSONL
// ---------------------------------------------------------------------------

/// A single usage record extracted from a JSONL line.
#[derive(Debug, Clone)]
pub struct UsageRecord {
    pub id: String,
    pub model: String,
    pub usage: Value,
    pub timestamp: String,
}

#[derive(Debug, Clone, Copy)]
struct UsageRecordRef<'a> {
    id: &'a str,
    model: &'a str,
    usage: &'a Value,
    timestamp: &'a Value,
}

fn extract_usage_record_ref(obj: &Value) -> Option<UsageRecordRef<'_>> {
    if !obj.is_object() {
        return None;
    }

    let msg = obj.get("message");
    if let Some(msg) = msg {
        if msg.get("usage").is_some() && msg.get("id").is_some() {
            let role = msg
                .get("role")
                .and_then(|r| r.as_str())
                .unwrap_or("assistant");
            if role != "assistant" {
                return None;
            }

            let timestamp = obj
                .get("timestamp")
                .or_else(|| obj.pointer("/data/message/timestamp"))
                .or_else(|| msg.get("timestamp"))?;

            return Some(UsageRecordRef {
                id: msg.get("id")?.as_str()?,
                model: msg
                    .get("model")
                    .and_then(|m| m.as_str())
                    .unwrap_or("unknown"),
                usage: msg.get("usage")?,
                timestamp,
            });
        }
    }

    let nested = obj.pointer("/data/message/message");
    if let Some(nested) = nested {
        if nested.get("usage").is_some() && nested.get("id").is_some() {
            let role = nested
                .get("role")
                .and_then(|r| r.as_str())
                .unwrap_or("assistant");
            if role != "assistant" {
                return None;
            }

            let timestamp = obj
                .pointer("/data/message/timestamp")
                .or_else(|| obj.get("timestamp"))
                .or_else(|| nested.get("timestamp"))?;

            return Some(UsageRecordRef {
                id: nested.get("id")?.as_str()?,
                model: nested
                    .get("model")
                    .and_then(|m| m.as_str())
                    .unwrap_or("unknown"),
                usage: nested.get("usage")?,
                timestamp,
            });
        }
    }

    None
}

/// Extract a usage record from a parsed JSONL object.
/// Handles both direct message records and nested (agent_progress) records.
pub fn extract_usage_record(obj: &Value) -> Option<UsageRecord> {
    let record = extract_usage_record_ref(obj)?;
    Some(UsageRecord {
        id: record.id.to_string(),
        model: record.model.to_string(),
        usage: record.usage.clone(),
        timestamp: value_to_timestamp_string(record.timestamp)?,
    })
}

/// Convert a serde_json::Value (string or number) to a timestamp string.
fn value_to_timestamp_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) => {
            // Convert numeric timestamp to ISO string for ymd_local
            let ts = n.as_f64()?;
            let millis = if ts > 1e12 { ts as i64 } else { (ts * 1000.0) as i64 };
            let secs = millis / 1000;
            let nsecs = ((millis % 1000) * 1_000_000) as u32;
            let dt = chrono::Utc.timestamp_opt(secs, nsecs).earliest()?;
            Some(dt.to_rfc3339())
        }
        _ => None,
    }
}

fn value_to_ymd(v: &Value) -> Option<String> {
    match v {
        Value::String(s) if !s.is_empty() => {
            if let Ok(n) = s.parse::<i64>() {
                let millis = if n > 1_000_000_000_000 { n } else { n * 1000 };
                let secs = millis / 1000;
                let nsecs = ((millis % 1000) * 1_000_000) as u32;
                let dt = chrono::Utc.timestamp_opt(secs, nsecs).earliest()?;
                return Some(dt.with_timezone(&Local).format("%Y-%m-%d").to_string());
            }
            ymd_local(s)
        }
        Value::Number(n) => {
            let ts = n.as_f64()?;
            let millis = if ts > 1e12 {
                ts as i64
            } else {
                (ts * 1000.0) as i64
            };
            let secs = millis / 1000;
            let nsecs = ((millis % 1000) * 1_000_000) as u32;
            let dt = chrono::Utc.timestamp_opt(secs, nsecs).earliest()?;
            Some(dt.with_timezone(&Local).format("%Y-%m-%d").to_string())
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// JSONL file parsing
// ---------------------------------------------------------------------------

/// Type alias for daily aggregation: date -> model_key -> [input, output, cache_read, cache_create]
type DailyMap = HashMap<String, HashMap<String, [u64; 4]>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClaudeProjectFileCache {
    mtime_ms: f64,
    size: u64,
    daily: DailyMap,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClaudeProjectsCache {
    version: u32,
    files: HashMap<String, ClaudeProjectFileCache>,
    global_daily: DailyMap,
}

impl Default for ClaudeProjectsCache {
    fn default() -> Self {
        Self {
            version: 2,
            files: HashMap::new(),
            global_daily: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClaudeSessionFileCache {
    mtime_ms: f64,
    size: u64,
    date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClaudeSessionsCache {
    version: u32,
    files: HashMap<String, ClaudeSessionFileCache>,
}

impl Default for ClaudeSessionsCache {
    fn default() -> Self {
        Self {
            version: 1,
            files: HashMap::new(),
        }
    }
}

/// Parse a single Claude project JSONL file.
/// Returns a map: date -> model_key -> [input, output, cache_read, cache_create].
pub fn parse_project_jsonl(path: &Path) -> DailyMap {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return HashMap::new(),
    };
    let reader = BufReader::new(file);

    // Dedup by message ID, keeping the record with the highest total
    struct Best {
        date: String,
        model_key: String,
        input: u64,
        output: u64,
        cache_read: u64,
        cache_create: u64,
        total: u64,
    }

    let mut best_by_id: HashMap<String, Best> = HashMap::new();

    for line in reader.lines() {
        let line = match line {
            Ok(line) => line,
            Err(_) => continue,
        };
        if line.trim().is_empty() {
            continue;
        }
        // Fast filter: skip lines without "usage"
        if !line.contains("\"usage\":") {
            continue;
        }

        let obj: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };

        let rec = match extract_usage_record_ref(&obj) {
            Some(r) => r,
            None => continue,
        };

        let u = rec.usage;
        let input = u.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
        let output = u.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
        let cache_read = u
            .get("cache_read_input_tokens")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let cache_create = u
            .get("cache_creation_input_tokens")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let total = input + output + cache_read + cache_create;

        let should_replace = match best_by_id.get(rec.id) {
            Some(prev) => total > prev.total,
            None => true,
        };

        if should_replace {
            let date = match value_to_ymd(rec.timestamp) {
                Some(d) => d,
                None => continue,
            };
            let model_key = normalize_claude_model(if rec.model.is_empty() {
                "unknown"
            } else {
                rec.model
            });

            best_by_id.insert(
                rec.id.to_string(),
                Best {
                    date,
                    model_key,
                    input,
                    output,
                    cache_read,
                    cache_create,
                    total,
                },
            );
        }
    }

    // Aggregate into daily map
    let mut daily: DailyMap = HashMap::new();
    for best in best_by_id.values() {
        let model_map = daily.entry(best.date.clone()).or_default();
        let agg = model_map
            .entry(best.model_key.clone())
            .or_insert([0, 0, 0, 0]);
        agg[0] += best.input;
        agg[1] += best.output;
        agg[2] += best.cache_read;
        agg[3] += best.cache_create;
    }

    daily
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Read ~/.claude/stats-cache.json and return aggregated Claude stats.
pub fn read_stats_cache() -> (Option<ClaudeStats>, Vec<String>) {
    let mut warnings = Vec::new();
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => {
            warnings.push("Cannot determine home directory for Claude stats".to_string());
            return (None, warnings);
        }
    };
    let file = home.join(".claude").join("stats-cache.json");
    let data = match try_read_json(&file) {
        Some(d) => d,
        None => {
            // Not a warning — file simply may not exist yet
            return (None, warnings);
        }
    };

    // dailyActivity
    let daily_activity: Vec<DailyActivity> = data
        .get("dailyActivity")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|d| {
                    Some(DailyActivity {
                        date: d.get("date")?.as_str()?.to_string(),
                        msg: d
                            .get("messageCount")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0),
                        sess: d
                            .get("sessionCount")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0),
                        tool: d
                            .get("toolCallCount")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    // dailyModelTokens
    let daily_model_tokens: Vec<HashMap<String, Value>> = data
        .get("dailyModelTokens")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|d| {
                    let date = d.get("date")?.as_str()?.to_string();
                    let mut entry: HashMap<String, Value> = HashMap::new();
                    entry.insert("date".to_string(), Value::String(date));

                    if let Some(by_model) = d.get("tokensByModel").and_then(|v| v.as_object()) {
                        for (model, tokens) in by_model {
                            let key = normalize_claude_model(model);
                            let tok_val = tokens.as_u64().unwrap_or(0);
                            let existing = entry
                                .get(&key)
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0);
                            entry.insert(
                                key,
                                Value::Number(serde_json::Number::from(existing + tok_val)),
                            );
                        }
                    }

                    Some(entry)
                })
                .collect()
        })
        .unwrap_or_default();

    // modelUsage
    let mut model_usage: HashMap<String, ModelUsage> = HashMap::new();
    if let Some(mu) = data.get("modelUsage").and_then(|v| v.as_object()) {
        for (raw_model, info) in mu {
            let name = friendly_claude_model(raw_model);
            let entry = model_usage.entry(name).or_default();
            entry.input += info
                .get("inputTokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            entry.output += info
                .get("outputTokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            entry.cache_read += info
                .get("cacheReadInputTokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            entry.cache_create += info
                .get("cacheCreationInputTokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
        }
    }

    // hourCounts
    let mut hour_counts: HashMap<String, u64> = HashMap::new();
    if let Some(hc) = data.get("hourCounts").and_then(|v| v.as_object()) {
        for (hour, count) in hc {
            if let Some(c) = count.as_u64() {
                hour_counts.insert(hour.clone(), c);
            }
        }
    }

    let last_computed_date = data
        .get("lastComputedDate")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let stats = Some(ClaudeStats {
        daily_activity,
        daily_model_tokens,
        model_usage,
        hour_counts,
        last_computed_date,
    });

    (stats, warnings)
}

/// Scan ~/.claude/.sessions/*.json for sessions after `last_computed_date`.
/// Returns a list of DailyActivity with only date and sess populated.
pub fn read_recent_sessions(last_computed_date: &str) -> (Vec<DailyActivity>, Vec<String>) {
    let mut warnings = Vec::new();
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => {
            warnings.push("Cannot determine home directory for Claude sessions".to_string());
            return (Vec::new(), warnings);
        }
    };
    let dir = home.join(".claude").join(".sessions");
    if !dir.exists() {
        return (Vec::new(), warnings);
    }

    let cache_file = app_cache_dir().join("usage-dashboard.claude-sessions-cache.json");
    let mut cache = load_sessions_cache(&cache_file);
    let mut cache_dirty = false;

    let cutoff = if last_computed_date.is_empty() {
        "0000-00-00"
    } else {
        last_computed_date
    };

    let mut sessions_by_date: HashMap<String, u64> = HashMap::new();

    let paths: Vec<PathBuf> = match fs::read_dir(&dir) {
        Ok(entries) => entries.flatten().map(|entry| entry.path()).collect(),
        Err(e) => {
            warnings.push(format!("Failed to read Claude sessions directory: {e}"));
            return (Vec::new(), warnings);
        }
    };

    for path in &paths {
        if !path.is_file() {
            continue;
        }
        let name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        if !name.ends_with(".json") {
            continue;
        }

        let file_key = path.to_string_lossy().to_string();
        let meta = match fs::metadata(path) {
            Ok(meta) => meta,
            Err(_) => continue,
        };
        let mtime_ms = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as f64)
            .unwrap_or(0.0);
        let size = meta.len();

        let cached_date = cache.files.get(&file_key).and_then(|cached| {
            if (cached.mtime_ms - mtime_ms).abs() < 1.0 && cached.size == size {
                cached.date.clone()
            } else {
                None
            }
        });

        let date = if let Some(date) = cached_date {
            date
        } else {
            let data = match try_read_json(path) {
                Some(d) => d,
                None => {
                    cache.files.remove(&file_key);
                    cache_dirty = true;
                    continue;
                }
            };

            let task_start = match data.get("taskStartTime") {
                Some(v) => v,
                None => {
                    cache.files.insert(
                        file_key.clone(),
                        ClaudeSessionFileCache {
                            mtime_ms,
                            size,
                            date: None,
                        },
                    );
                    cache_dirty = true;
                    continue;
                }
            };

            let date = match fmt_date(task_start) {
                Some(d) => d,
                None => {
                    cache.files.insert(
                        file_key.clone(),
                        ClaudeSessionFileCache {
                            mtime_ms,
                            size,
                            date: None,
                        },
                    );
                    cache_dirty = true;
                    continue;
                }
            };

            cache.files.insert(
                file_key.clone(),
                ClaudeSessionFileCache {
                    mtime_ms,
                    size,
                    date: Some(date.clone()),
                },
            );
            cache_dirty = true;
            date
        };

        if date.as_str() <= cutoff {
            continue;
        }

        *sessions_by_date.entry(date).or_insert(0) += 1;
    }

    let seen_files: HashSet<String> = paths
        .iter()
        .filter_map(|path| {
            if !path.is_file() {
                return None;
            }
            let name = path.file_name()?.to_str()?;
            if !name.ends_with(".json") {
                return None;
            }
            Some(path.to_string_lossy().to_string())
        })
        .collect();
    let stale_files: Vec<String> = cache
        .files
        .keys()
        .filter(|key| !seen_files.contains(*key))
        .cloned()
        .collect();
    if !stale_files.is_empty() {
        cache_dirty = true;
        for key in stale_files {
            cache.files.remove(&key);
        }
    }

    if cache_dirty {
        write_pretty_json(&cache_file, &cache);
    }

    let mut result: Vec<DailyActivity> = sessions_by_date
        .into_iter()
        .map(|(date, sess)| DailyActivity {
            date,
            msg: 0,
            sess,
            tool: 0,
        })
        .collect();
    result.sort_by(|a, b| a.date.cmp(&b.date));
    (result, warnings)
}

/// Parse all JSONL files in ~/.claude/projects/ and return aggregated token data.
///
/// Uses a file cache at `<cache_dir>/usage-dashboard.claude-projects-cache.json`
/// to avoid re-parsing unchanged files (compared by mtime_ms and size).
///
/// If `cache_dir` is None, defaults to the user's home directory.
pub fn read_project_tokens(cache_dir: Option<&str>) -> (Option<ClaudeProjectTokens>, Vec<String>) {
    let mut warnings = Vec::new();
    let home = match dirs::home_dir() {
        Some(h) => h,
        None => {
            warnings.push("Cannot determine home directory for Claude projects".to_string());
            return (None, warnings);
        }
    };
    let projects_dir = home.join(".claude").join("projects");
    if !projects_dir.exists() {
        return (None, warnings);
    }

    let base = cache_dir
        .map(PathBuf::from)
        .unwrap_or_else(app_cache_dir);
    let _ = fs::create_dir_all(&base);
    let cache_file = base.join("usage-dashboard.claude-projects-cache.json");

    let mut cache = load_projects_cache(&cache_file);
    let files = list_files_recursive(&projects_dir, ".jsonl");
    let mut seen: HashSet<String> = HashSet::new();
    let mut cache_dirty = false;

    for file_path in files {
        let file_key = file_path.to_string_lossy().to_string();
        seen.insert(file_key.clone());

        let meta = match fs::metadata(&file_path) {
            Ok(meta) => meta,
            Err(_) => continue,
        };

        let mtime_ms = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as f64)
            .unwrap_or(0.0);
        let size = meta.len();

        let unchanged = cache
            .files
            .get(&file_key)
            .map(|cached| (cached.mtime_ms - mtime_ms).abs() < 1.0 && cached.size == size)
            .unwrap_or(false);

        if unchanged {
            continue;
        }

        let parsed_daily = parse_project_jsonl(&file_path);
        if let Some(previous) = cache.files.get(&file_key) {
            subtract_daily_map(&mut cache.global_daily, &previous.daily);
        }
        add_daily_map(&mut cache.global_daily, &parsed_daily);
        cache.files.insert(
            file_key,
            ClaudeProjectFileCache {
                mtime_ms,
                size,
                daily: parsed_daily,
            },
        );
        cache_dirty = true;
    }

    let removed_files: Vec<String> = cache
        .files
        .keys()
        .filter(|key| !seen.contains(*key))
        .cloned()
        .collect();
    if !removed_files.is_empty() {
        cache_dirty = true;
        for key in removed_files {
            if let Some(previous) = cache.files.remove(&key) {
                subtract_daily_map(&mut cache.global_daily, &previous.daily);
            }
        }
    }

    prune_daily_map(&mut cache.global_daily);

    if cache_dirty {
        write_pretty_json(&cache_file, &cache);
    }

    let mut dates: Vec<&String> = cache.global_daily.keys().collect();
    dates.sort();

    let daily_model_tokens: Vec<HashMap<String, Value>> = dates
        .iter()
        .map(|date| {
            let mut entry: HashMap<String, Value> = HashMap::new();
            entry.insert("date".to_string(), Value::String((*date).clone()));
            if let Some(models) = cache.global_daily.get(*date) {
                for (model_key, arr) in models {
                    let total = arr[0] + arr[1] + arr[2] + arr[3];
                    let existing = entry
                        .get(model_key)
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0);
                    entry.insert(
                        model_key.clone(),
                        Value::Number(serde_json::Number::from(existing + total)),
                    );
                }
            }
            entry
        })
        .collect();

    let mut model_usage: HashMap<String, ModelUsage> = HashMap::new();
    for models in cache.global_daily.values() {
        for (model_key, arr) in models {
            let name = friendly_claude_model(model_key);
            let entry = model_usage.entry(name).or_default();
            entry.input += arr[0];
            entry.output += arr[1];
            entry.cache_read += arr[2];
            entry.cache_create += arr[3];
        }
    }

    let result = Some(ClaudeProjectTokens {
        daily_model_tokens,
        model_usage,
    });

    (result, warnings)
}

// ---------------------------------------------------------------------------
// Cache helpers
// ---------------------------------------------------------------------------

fn load_projects_cache(path: &Path) -> ClaudeProjectsCache {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(_) => return ClaudeProjectsCache::default(),
    };
    let cache: ClaudeProjectsCache = match serde_json::from_str(&content) {
        Ok(cache) => cache,
        Err(_) => return ClaudeProjectsCache::default(),
    };
    if cache.version == 2 {
        cache
    } else {
        ClaudeProjectsCache::default()
    }
}

fn load_sessions_cache(path: &Path) -> ClaudeSessionsCache {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(_) => return ClaudeSessionsCache::default(),
    };
    let cache: ClaudeSessionsCache = match serde_json::from_str(&content) {
        Ok(cache) => cache,
        Err(_) => return ClaudeSessionsCache::default(),
    };
    if cache.version == 1 {
        cache
    } else {
        ClaudeSessionsCache::default()
    }
}

fn add_daily_map(target: &mut DailyMap, source: &DailyMap) {
    for (date, models) in source {
        let target_models = target.entry(date.clone()).or_default();
        for (model_key, arr) in models {
            let entry = target_models.entry(model_key.clone()).or_insert([0, 0, 0, 0]);
            entry[0] += arr[0];
            entry[1] += arr[1];
            entry[2] += arr[2];
            entry[3] += arr[3];
        }
    }
}

fn subtract_daily_map(target: &mut DailyMap, source: &DailyMap) {
    for (date, models) in source {
        if let Some(target_models) = target.get_mut(date) {
            for (model_key, arr) in models {
                if let Some(entry) = target_models.get_mut(model_key) {
                    entry[0] = entry[0].saturating_sub(arr[0]);
                    entry[1] = entry[1].saturating_sub(arr[1]);
                    entry[2] = entry[2].saturating_sub(arr[2]);
                    entry[3] = entry[3].saturating_sub(arr[3]);
                }
            }
        }
    }
}

fn prune_daily_map(daily: &mut DailyMap) {
    let dates_to_remove: Vec<String> = daily
        .iter_mut()
        .filter_map(|(date, models)| {
            let empty_models: Vec<String> = models
                .iter()
                .filter(|(_, arr)| arr.iter().all(|value| *value == 0))
                .map(|(model, _)| model.clone())
                .collect();
            for model in empty_models {
                models.remove(&model);
            }
            if models.is_empty() {
                Some(date.clone())
            } else {
                None
            }
        })
        .collect();

    for date in dates_to_remove {
        daily.remove(&date);
    }
}

#[cfg(test)]
fn serialize_daily_map(daily: &DailyMap) -> Value {
    serde_json::to_value(daily).unwrap_or(Value::Null)
}

#[cfg(test)]
fn deserialize_daily_map(val: Option<&Value>) -> DailyMap {
    val.cloned()
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pricing::normalize_claude_model;
    use serde_json::json;

    // ── extract_usage_record: direct message ─────────────────────────────

    #[test]
    fn extract_direct_message() {
        let obj = json!({
            "timestamp": "2025-06-15T10:30:00Z",
            "message": {
                "id": "msg_123",
                "role": "assistant",
                "model": "claude-sonnet-4-5-20250514",
                "usage": {
                    "input_tokens": 1000,
                    "output_tokens": 500,
                    "cache_read_input_tokens": 200,
                    "cache_creation_input_tokens": 100
                }
            }
        });

        let rec = extract_usage_record(&obj).unwrap();
        assert_eq!(rec.id, "msg_123");
        assert_eq!(rec.model, "claude-sonnet-4-5-20250514");
        assert_eq!(rec.timestamp, "2025-06-15T10:30:00Z");
        assert_eq!(
            rec.usage.get("input_tokens").unwrap().as_u64().unwrap(),
            1000
        );
        assert_eq!(
            rec.usage.get("output_tokens").unwrap().as_u64().unwrap(),
            500
        );
    }

    #[test]
    fn extract_direct_message_non_assistant_rejected() {
        let obj = json!({
            "timestamp": "2025-06-15T10:30:00Z",
            "message": {
                "id": "msg_456",
                "role": "user",
                "model": "claude-sonnet-4-5",
                "usage": { "input_tokens": 100 }
            }
        });
        assert!(extract_usage_record(&obj).is_none());
    }

    #[test]
    fn extract_direct_message_no_timestamp_rejected() {
        let obj = json!({
            "message": {
                "id": "msg_789",
                "role": "assistant",
                "model": "claude-sonnet-4-5",
                "usage": { "input_tokens": 100 }
            }
        });
        assert!(extract_usage_record(&obj).is_none());
    }

    // ── extract_usage_record: nested (agent_progress) message ────────────

    #[test]
    fn extract_nested_message() {
        let obj = json!({
            "timestamp": "2025-06-15T11:00:00Z",
            "data": {
                "message": {
                    "timestamp": "2025-06-15T11:00:01Z",
                    "message": {
                        "id": "msg_nested_1",
                        "role": "assistant",
                        "model": "claude-opus-4-5-20250514",
                        "usage": {
                            "input_tokens": 2000,
                            "output_tokens": 1000,
                            "cache_read_input_tokens": 500,
                            "cache_creation_input_tokens": 300
                        }
                    }
                }
            }
        });

        let rec = extract_usage_record(&obj).unwrap();
        assert_eq!(rec.id, "msg_nested_1");
        assert_eq!(rec.model, "claude-opus-4-5-20250514");
        // Should prefer data.message.timestamp
        assert_eq!(rec.timestamp, "2025-06-15T11:00:01Z");
        assert_eq!(
            rec.usage.get("input_tokens").unwrap().as_u64().unwrap(),
            2000
        );
    }

    #[test]
    fn extract_nested_non_assistant_rejected() {
        let obj = json!({
            "data": {
                "message": {
                    "timestamp": "2025-06-15T11:00:00Z",
                    "message": {
                        "id": "msg_nested_2",
                        "role": "user",
                        "model": "claude-sonnet-4-5",
                        "usage": { "input_tokens": 100 }
                    }
                }
            }
        });
        assert!(extract_usage_record(&obj).is_none());
    }

    // ── extract_usage_record: edge cases ─────────────────────────────────

    #[test]
    fn extract_non_object_returns_none() {
        assert!(extract_usage_record(&json!(42)).is_none());
        assert!(extract_usage_record(&json!("hello")).is_none());
        assert!(extract_usage_record(&json!(null)).is_none());
    }

    #[test]
    fn extract_empty_object_returns_none() {
        assert!(extract_usage_record(&json!({})).is_none());
    }

    #[test]
    fn extract_message_without_usage_returns_none() {
        let obj = json!({
            "timestamp": "2025-06-15T10:30:00Z",
            "message": {
                "id": "msg_no_usage",
                "role": "assistant",
                "model": "claude-sonnet-4-5"
            }
        });
        assert!(extract_usage_record(&obj).is_none());
    }

    #[test]
    fn extract_message_without_id_returns_none() {
        let obj = json!({
            "timestamp": "2025-06-15T10:30:00Z",
            "message": {
                "role": "assistant",
                "model": "claude-sonnet-4-5",
                "usage": { "input_tokens": 100 }
            }
        });
        assert!(extract_usage_record(&obj).is_none());
    }

    // ── JSONL parsing with deduplication ──────────────────────────────────

    #[test]
    fn parse_jsonl_deduplication() {
        // Create a temp JSONL file with two records for the same message ID
        let dir = std::env::temp_dir().join("claude_reader_test_dedup");
        let _ = fs::create_dir_all(&dir);
        let file = dir.join("test_dedup.jsonl");

        // Same message ID, first with lower total, second with higher
        let line1 = json!({
            "timestamp": "2025-06-15T10:00:00Z",
            "message": {
                "id": "msg_dup",
                "role": "assistant",
                "model": "claude-sonnet-4-5-20250514",
                "usage": {
                    "input_tokens": 100,
                    "output_tokens": 50,
                    "cache_read_input_tokens": 0,
                    "cache_creation_input_tokens": 0
                }
            }
        });

        let line2 = json!({
            "timestamp": "2025-06-15T10:00:00Z",
            "message": {
                "id": "msg_dup",
                "role": "assistant",
                "model": "claude-sonnet-4-5-20250514",
                "usage": {
                    "input_tokens": 500,
                    "output_tokens": 200,
                    "cache_read_input_tokens": 100,
                    "cache_creation_input_tokens": 50
                }
            }
        });

        // Different message ID
        let line3 = json!({
            "timestamp": "2025-06-15T10:05:00Z",
            "message": {
                "id": "msg_other",
                "role": "assistant",
                "model": "claude-opus-4-5-20250514",
                "usage": {
                    "input_tokens": 300,
                    "output_tokens": 100,
                    "cache_read_input_tokens": 0,
                    "cache_creation_input_tokens": 0
                }
            }
        });

        let content = format!("{}\n{}\n{}\n", line1, line2, line3);
        fs::write(&file, &content).unwrap();

        let daily = parse_project_jsonl(&file);

        // Clean up
        let _ = fs::remove_dir_all(&dir);

        // Should have one date entry
        assert_eq!(daily.len(), 1);

        let date_key = daily.keys().next().unwrap();
        let models = &daily[date_key];

        // msg_dup should use the second (higher total) record: 500+200+100+50=850
        let sonnet_key = normalize_claude_model("claude-sonnet-4-5-20250514");
        let sonnet = models.get(&sonnet_key).unwrap();
        assert_eq!(sonnet[0], 500); // input
        assert_eq!(sonnet[1], 200); // output
        assert_eq!(sonnet[2], 100); // cache_read
        assert_eq!(sonnet[3], 50);  // cache_create

        // msg_other
        let opus_key = normalize_claude_model("claude-opus-4-5-20250514");
        let opus = models.get(&opus_key).unwrap();
        assert_eq!(opus[0], 300);
        assert_eq!(opus[1], 100);
        assert_eq!(opus[2], 0);
        assert_eq!(opus[3], 0);
    }

    #[test]
    fn parse_jsonl_skips_non_usage_lines() {
        let dir = std::env::temp_dir().join("claude_reader_test_skip");
        let _ = fs::create_dir_all(&dir);
        let file = dir.join("test_skip.jsonl");

        // Line without "usage": should be skipped
        let line1 = r#"{"type":"system","data":"some info"}"#;
        // Line with "usage": should be parsed
        let line2 = json!({
            "timestamp": "2025-06-15T10:00:00Z",
            "message": {
                "id": "msg_only",
                "role": "assistant",
                "model": "claude-sonnet-4-5",
                "usage": {
                    "input_tokens": 100,
                    "output_tokens": 50,
                    "cache_read_input_tokens": 0,
                    "cache_creation_input_tokens": 0
                }
            }
        });

        let content = format!("{}\n{}\n", line1, line2);
        fs::write(&file, &content).unwrap();

        let daily = parse_project_jsonl(&file);
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(daily.len(), 1);
        let models = daily.values().next().unwrap();
        assert_eq!(models.len(), 1);
    }

    #[test]
    fn parse_jsonl_nonexistent_file() {
        let daily = parse_project_jsonl(Path::new("/nonexistent/file.jsonl"));
        assert!(daily.is_empty());
    }

    // ── Model normalization uses pricing.rs ──────────────────────────────

    #[test]
    fn model_normalization_uses_pricing() {
        // Verify that the reader uses the same normalization functions from pricing.rs
        assert_eq!(normalize_claude_model("claude-sonnet-4-5-20250514"), "claude-sonnet-4-5");
        assert_eq!(normalize_claude_model("claude-opus-4.6-20250514"), "claude-opus-4-6");
        assert_eq!(
            crate::pricing::friendly_claude_model("claude-sonnet-4-5"),
            "Claude Sonnet 4.5"
        );
        assert_eq!(
            crate::pricing::friendly_claude_model("opus-4-6-thinking"),
            "Opus 4.6 Thinking"
        );
    }

    // ── ymd_local ────────────────────────────────────────────────────────

    #[test]
    fn ymd_local_rfc3339() {
        // This should return a valid YYYY-MM-DD string
        let result = ymd_local("2025-06-15T10:30:00Z");
        assert!(result.is_some());
        let date = result.unwrap();
        // We cannot check exact date since it depends on local timezone,
        // but it should be a valid date string
        assert_eq!(date.len(), 10);
        assert!(date.starts_with("2025-06-1")); // could be 14 or 15 depending on tz
    }

    #[test]
    fn ymd_local_invalid() {
        assert!(ymd_local("not a date").is_none());
        assert!(ymd_local("").is_none());
    }

    // ── list_files_recursive ─────────────────────────────────────────────

    #[test]
    fn list_files_recursive_finds_files() {
        let dir = std::env::temp_dir().join("claude_reader_test_list");
        let sub = dir.join("sub");
        let _ = fs::create_dir_all(&sub);

        fs::write(dir.join("a.jsonl"), "").unwrap();
        fs::write(dir.join("b.txt"), "").unwrap();
        fs::write(sub.join("c.jsonl"), "").unwrap();

        let found = list_files_recursive(&dir, ".jsonl");
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(found.len(), 2);
        let names: Vec<String> = found
            .iter()
            .filter_map(|p| p.file_name()?.to_str().map(String::from))
            .collect();
        assert!(names.contains(&"a.jsonl".to_string()));
        assert!(names.contains(&"c.jsonl".to_string()));
    }

    #[test]
    fn list_files_recursive_nonexistent_dir() {
        let found = list_files_recursive(Path::new("/nonexistent/dir"), ".jsonl");
        assert!(found.is_empty());
    }

    // ── Cache serialization roundtrip ────────────────────────────────────

    #[test]
    fn daily_map_cache_roundtrip() {
        let mut daily: DailyMap = HashMap::new();
        let mut models = HashMap::new();
        models.insert("claude-sonnet-4-5".to_string(), [100, 50, 20, 10]);
        models.insert("claude-opus-4-5".to_string(), [200, 100, 0, 0]);
        daily.insert("2025-06-15".to_string(), models);

        let serialized = serialize_daily_map(&daily);
        let deserialized = deserialize_daily_map(Some(&serialized));

        assert_eq!(daily.len(), deserialized.len());
        for (date, models) in &daily {
            let de_models = deserialized.get(date).unwrap();
            for (model, arr) in models {
                assert_eq!(de_models.get(model).unwrap(), arr);
            }
        }
    }
}
