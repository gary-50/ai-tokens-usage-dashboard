use std::collections::{HashMap, HashSet};

use crate::pricing::{
    codex_model_key, friendly_codex_model, get_codex_price_with_custom, CustomPricing,
    CODEX_INPUT_RATIO,
};
use crate::types::{CodexDailyEntry, CodexModelCacheEntry, CodexModelEntry, CodexThread, DailyCost};
use super::helpers::{calc_codex_cost_from_price, calc_codex_estimate_from_price, normalize_codex_breakdown};

pub(super) struct CodexAggResult {
    pub codex_daily: Vec<CodexDailyEntry>,
    pub codex_daily_cost: Vec<DailyCost>,
    pub codex_by_model: Vec<CodexModelEntry>,
    pub codex_daily_by_model: Vec<HashMap<String, serde_json::Value>>,
    pub all_codex_model_keys: HashSet<String>,
    pub codex_hour_counts: HashMap<String, u64>,
    pub codex_total_tokens: u64,
    pub codex_total_sessions: u64,
    pub codex_input_tokens: u64,
    pub codex_output_tokens: u64,
    pub codex_cached_tokens: u64,
    pub codex_reasoning_tokens: u64,
    pub codex_breakdown_available: bool,
    pub codex_breakdown_estimated: bool,
    pub codex_cost_estimated: bool,
    pub codex_estimated_sessions: u64,
    pub codex_estimated_tokens: u64,
    pub codex_unpriced_tokens: u64,
    pub codex_unpriced_sessions: u64,
    pub codex_cost_by_key: HashMap<String, (u64, f64)>,
}

pub(super) fn aggregate_codex(
    codex_threads: Option<&[CodexThread]>,
    model_cache: &HashMap<String, CodexModelCacheEntry>,
    custom: &CustomPricing,
) -> CodexAggResult {
    let mut codex_daily_map: HashMap<String, (u64, u64)> = HashMap::new();
    let mut codex_by_model_agg: HashMap<String, (u64, u64, f64)> = HashMap::new();
    let mut codex_daily_by_model_map: HashMap<String, HashMap<String, u64>> = HashMap::new();
    let mut codex_daily_cost_map: HashMap<String, f64> = HashMap::new();
    let mut codex_total_tokens: u64 = 0;
    let mut codex_total_sessions: u64 = 0;
    let mut codex_input_tokens: u64 = 0;
    let mut codex_output_tokens: u64 = 0;
    let mut codex_cached_tokens: u64 = 0;
    let mut codex_reasoning_tokens: u64 = 0;
    let mut codex_breakdown_available: bool = false;
    let mut codex_breakdown_estimated: bool = false;
    let mut codex_cost_estimated: bool = false;
    let mut codex_estimated_sessions: u64 = 0;
    let mut codex_estimated_tokens: u64 = 0;
    let mut codex_unpriced_tokens: u64 = 0;
    let mut codex_unpriced_sessions: u64 = 0;
    let mut codex_cost_by_key: HashMap<String, (u64, f64)> = HashMap::new();

    if let Some(threads) = codex_threads {
        for t in threads {
            let date = &t.date;
            let tokens = t.tokens_used;
            let rp = &t.rollout_path;
            let cache_entry = model_cache.get(rp.as_str());

            let model_raw = cache_entry
                .map(|e| e.model.as_str())
                .unwrap_or("unknown");
            let model_friendly = friendly_codex_model(model_raw);
            let m_key = codex_model_key(model_raw);
            let breakdown = cache_entry.and_then(normalize_codex_breakdown);
            let price = get_codex_price_with_custom(&m_key, custom);
            let price_known = price.is_some();

            // Daily map
            let daily = codex_daily_map.entry(date.clone()).or_insert((0, 0));
            daily.0 += 1;
            daily.1 += tokens;

            // By model aggregate
            let by_model = codex_by_model_agg
                .entry(model_friendly.clone())
                .or_insert((0, 0, 0.0));
            by_model.0 += 1;
            by_model.1 += tokens;

            // Daily by model
            let daily_model = codex_daily_by_model_map
                .entry(date.clone())
                .or_default();
            *daily_model.entry(m_key.clone()).or_insert(0) += tokens;

            // Cost by key
            let cost_entry = codex_cost_by_key
                .entry(m_key.clone())
                .or_insert((0, 0.0));
            cost_entry.0 += tokens;

            codex_total_tokens += tokens;
            codex_total_sessions += 1;

            let mut thread_cost: f64 = 0.0;

            if let Some(bd) = breakdown {
                codex_input_tokens += bd.input;
                codex_output_tokens += bd.output;
                codex_cached_tokens += bd.cached;
                codex_reasoning_tokens += bd.reasoning;
                if tokens > 0 {
                    codex_breakdown_available = true;
                }
                thread_cost =
                    calc_codex_cost_from_price(price.as_ref(), bd.input, bd.output, bd.cached);
            } else if tokens > 0 {
                let estimated_input = ((tokens as f64) * CODEX_INPUT_RATIO).round() as u64;
                let estimated_output = tokens.saturating_sub(estimated_input);
                codex_input_tokens += estimated_input;
                codex_output_tokens += estimated_output;
                codex_breakdown_estimated = true;
                codex_cost_estimated = true;
                codex_estimated_sessions += 1;
                codex_estimated_tokens += tokens;
                thread_cost = calc_codex_estimate_from_price(price.as_ref(), tokens);
            }

            if !price_known && tokens > 0 {
                codex_cost_estimated = true;
                codex_unpriced_tokens += tokens;
                codex_unpriced_sessions += 1;
            }

            *codex_daily_cost_map.entry(date.clone()).or_insert(0.0) += thread_cost;
            by_model.2 += thread_cost;
            cost_entry.1 += thread_cost;
        }
    }

    // Build sorted arrays from maps
    let mut codex_daily: Vec<CodexDailyEntry> = codex_daily_map
        .into_iter()
        .map(|(date, (sess, tokens))| CodexDailyEntry { date, sess, tokens })
        .collect();
    codex_daily.sort_by(|a, b| a.date.cmp(&b.date));

    let mut codex_daily_cost: Vec<DailyCost> = codex_daily_cost_map
        .into_iter()
        .map(|(date, cost)| DailyCost { date, cost })
        .collect();
    codex_daily_cost.sort_by(|a, b| a.date.cmp(&b.date));

    let mut codex_by_model: Vec<CodexModelEntry> = codex_by_model_agg
        .into_iter()
        .map(|(model, (sessions, tokens, cost))| CodexModelEntry {
            model,
            sessions,
            tokens,
            cost,
        })
        .collect();
    codex_by_model.sort_by(|a, b| b.tokens.cmp(&a.tokens));

    let mut codex_daily_by_model: Vec<HashMap<String, serde_json::Value>> =
        codex_daily_by_model_map
            .into_iter()
            .map(|(date, models)| {
                let mut entry: HashMap<String, serde_json::Value> = HashMap::new();
                entry.insert("date".to_string(), serde_json::Value::String(date));
                for (k, v) in models {
                    entry.insert(k, serde_json::Value::from(v));
                }
                entry
            })
            .collect();
    codex_daily_by_model.sort_by(|a, b| {
        let da = a.get("date").and_then(|v| v.as_str()).unwrap_or("");
        let db = b.get("date").and_then(|v| v.as_str()).unwrap_or("");
        da.cmp(db)
    });

    let mut all_codex_model_keys: HashSet<String> = HashSet::new();
    for entry in &codex_daily_by_model {
        for key in entry.keys() {
            if key != "date" {
                all_codex_model_keys.insert(key.clone());
            }
        }
    }

    // Hourly distribution
    let mut codex_hour_counts: HashMap<String, u64> = HashMap::new();
    if let Some(threads) = codex_threads {
        for t in threads {
            if t.hour.is_empty() {
                continue;
            }
            if let Ok(h) = t.hour.parse::<u32>() {
                *codex_hour_counts.entry(h.to_string()).or_insert(0) += 1;
            }
        }
    }

    CodexAggResult {
        codex_daily,
        codex_daily_cost,
        codex_by_model,
        codex_daily_by_model,
        all_codex_model_keys,
        codex_hour_counts,
        codex_total_tokens,
        codex_total_sessions,
        codex_input_tokens,
        codex_output_tokens,
        codex_cached_tokens,
        codex_reasoning_tokens,
        codex_breakdown_available,
        codex_breakdown_estimated,
        codex_cost_estimated,
        codex_estimated_sessions,
        codex_estimated_tokens,
        codex_unpriced_tokens,
        codex_unpriced_sessions,
        codex_cost_by_key,
    }
}
