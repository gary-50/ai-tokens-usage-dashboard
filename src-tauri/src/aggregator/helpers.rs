use std::collections::HashMap;

use crate::pricing::CodexPrice;
use crate::pricing::CODEX_INPUT_RATIO;
use crate::types::{CodexModelCacheEntry, DailyTokens, ModelUsage};

// ---------------------------------------------------------------------------
// Merge model usage maps (JSONL + stats-cache with delta recovery)
// ---------------------------------------------------------------------------

pub(super) fn merge_model_usage(
    jsonl_usage: Option<&HashMap<String, ModelUsage>>,
    cache_usage: Option<&HashMap<String, ModelUsage>>,
) -> HashMap<String, ModelUsage> {
    let mut merged: HashMap<String, ModelUsage> = HashMap::new();

    if let Some(ju) = jsonl_usage {
        for (name, m) in ju {
            merged.insert(
                name.clone(),
                ModelUsage {
                    input: m.input,
                    output: m.output,
                    cache_read: m.cache_read,
                    cache_create: m.cache_create,
                },
            );
        }
    }

    if let Some(cu) = cache_usage {
        for (name, m) in cu {
            let entry = merged.entry(name.clone()).or_default();
            // For each field, apply delta: if cache value exceeds merged, add the difference
            let fields = [
                (m.input, &mut entry.input),
                (m.output, &mut entry.output),
                (m.cache_read, &mut entry.cache_read),
                (m.cache_create, &mut entry.cache_create),
            ];
            for (cache_val, merged_val) in fields {
                if cache_val > *merged_val {
                    let delta = cache_val - *merged_val;
                    *merged_val += delta;
                }
            }
        }
    }

    merged
}

// ---------------------------------------------------------------------------
// Merge daily model-token arrays with delta recovery
// ---------------------------------------------------------------------------

pub(super) fn merge_daily(
    jsonl_daily: &[HashMap<String, serde_json::Value>],
    cache_daily: &[HashMap<String, serde_json::Value>],
) -> Vec<HashMap<String, serde_json::Value>> {
    if cache_daily.is_empty() {
        return jsonl_daily.to_vec();
    }
    if jsonl_daily.is_empty() {
        return cache_daily.to_vec();
    }

    let mut by_date: HashMap<String, HashMap<String, serde_json::Value>> = HashMap::new();

    for entry in jsonl_daily {
        if let Some(serde_json::Value::String(date)) = entry.get("date") {
            by_date.insert(date.clone(), entry.clone());
        }
    }

    for entry in cache_daily {
        let date = match entry.get("date") {
            Some(serde_json::Value::String(d)) => d.clone(),
            _ => continue,
        };

        if let Some(existing) = by_date.get_mut(&date) {
            for (key, val) in entry {
                if key == "date" {
                    continue;
                }
                let cache_num = val.as_f64().unwrap_or(0.0);
                let existing_num = existing
                    .get(key)
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                let delta = cache_num - existing_num;
                if delta > 0.0 {
                    existing.insert(
                        key.clone(),
                        serde_json::Value::from(existing_num + delta),
                    );
                }
            }
        } else {
            by_date.insert(date, entry.clone());
        }
    }

    let mut result: Vec<HashMap<String, serde_json::Value>> = by_date.into_values().collect();
    result.sort_by(|a, b| {
        let da = a
            .get("date")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let db = b
            .get("date")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        da.cmp(db)
    });
    result
}

// ---------------------------------------------------------------------------
// Normalize codex breakdown from cache entry
// ---------------------------------------------------------------------------

pub(super) struct NormalizedBreakdown {
    pub input: u64,
    pub output: u64,
    pub cached: u64,
    pub reasoning: u64,
}

pub(super) fn normalize_codex_breakdown(
    cache_entry: &CodexModelCacheEntry,
) -> Option<NormalizedBreakdown> {
    let input_val = cache_entry.input?;
    let input = input_val;
    let output = cache_entry.output.unwrap_or(0);
    let cached = cache_entry.cached.unwrap_or(0).min(input);
    let reasoning = cache_entry.reasoning.unwrap_or(0).min(output);
    Some(NormalizedBreakdown {
        input,
        output,
        cached,
        reasoning,
    })
}

// ---------------------------------------------------------------------------
// Small utilities
// ---------------------------------------------------------------------------

pub(super) fn json_value_to_u64(value: &serde_json::Value) -> u64 {
    value
        .as_u64()
        .unwrap_or_else(|| value.as_f64().map(|f| f as u64).unwrap_or(0))
}

pub(super) fn model_usage_total(usage: &ModelUsage) -> u64 {
    usage.input + usage.output + usage.cache_read + usage.cache_create
}

pub(super) fn daily_key_has_tokens(
    entries: &[HashMap<String, serde_json::Value>],
    key: &str,
) -> bool {
    entries
        .iter()
        .any(|entry| entry.get(key).map(json_value_to_u64).unwrap_or(0) > 0)
}

pub(super) fn build_daily_tokens(
    entries: &[HashMap<String, serde_json::Value>],
) -> Vec<DailyTokens> {
    entries
        .iter()
        .map(|entry| {
            let date = entry
                .get("date")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let tokens = entry
                .iter()
                .filter(|(key, _)| key.as_str() != "date")
                .map(|(_, value)| json_value_to_u64(value))
                .sum();
            DailyTokens { date, tokens }
        })
        .collect()
}

pub(super) fn calc_codex_cost_from_price(
    price: Option<&CodexPrice>,
    input: u64,
    output: u64,
    cached_input: u64,
) -> f64 {
    let Some(price) = price else {
        return 0.0;
    };

    let safe_input = input as f64;
    let safe_output = output as f64;
    let safe_cached = (cached_input as f64).min(safe_input).max(0.0);
    let uncached = safe_input - safe_cached;
    (uncached * price.input + safe_cached * price.cached_input + safe_output * price.output)
        / 1_000_000.0
}

pub(super) fn calc_codex_estimate_from_price(
    price: Option<&CodexPrice>,
    total_tokens: u64,
) -> f64 {
    let Some(price) = price else {
        return 0.0;
    };

    let blended = CODEX_INPUT_RATIO * price.input + (1.0 - CODEX_INPUT_RATIO) * price.output;
    total_tokens as f64 * blended / 1_000_000.0
}
