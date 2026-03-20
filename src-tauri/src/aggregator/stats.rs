use std::collections::{HashMap, HashSet};

use crate::pricing::{
    calc_claude_cost_custom, claude_key_labels, claude_name_to_key, codex_key_labels,
    friendly_codex_model, get_claude_price_with_custom, get_codex_price_with_custom,
    CustomPricing, CODEX_INPUT_RATIO,
};
use crate::types::DashboardData;
use super::helpers::{build_daily_tokens, model_usage_total};
use super::claude::ClaudeAggResult;
use super::codex::CodexAggResult;
use super::filtering::{FilteredClaude, FilteredCodex};

pub(super) fn compute_and_assemble(
    claude_agg: ClaudeAggResult,
    filtered_claude: FilteredClaude,
    codex_agg: CodexAggResult,
    filtered_codex: FilteredCodex,
    has_claude_data: bool,
    has_codex_data: bool,
    warnings: Vec<String>,
    custom: &CustomPricing,
) -> DashboardData {
    let claude_daily_tokens = build_daily_tokens(&filtered_claude.claude_model_tokens_daily);

    // Claude token totals
    let mut claude_total_tokens: u64 = 0;
    let mut claude_input_tokens: u64 = 0;
    let mut claude_output_tokens: u64 = 0;
    let mut claude_cache_tokens: u64 = 0;
    for usage in filtered_claude.claude_model_usage.values() {
        claude_total_tokens += model_usage_total(usage);
        claude_input_tokens += usage.input;
        claude_output_tokens += usage.output;
        claude_cache_tokens += usage.cache_read + usage.cache_create;
    }
    let cache_percent = if claude_total_tokens > 0 {
        ((claude_cache_tokens as f64 / claude_total_tokens as f64) * 100.0).round()
    } else {
        0.0
    };

    // Claude cost
    let mut claude_total_cost: f64 = 0.0;
    let mut claude_model_cost: HashMap<String, f64> = HashMap::new();
    for (name, usage) in &filtered_claude.claude_model_usage {
        let cost = calc_claude_cost_custom(
            name,
            usage.input,
            usage.output,
            usage.cache_read,
            usage.cache_create,
            custom,
        );
        claude_model_cost.insert(name.clone(), cost);
        claude_total_cost += cost;
    }

    // Claude blended rates — iterate all known + runtime-discovered keys
    let claude_name_to_key_map = claude_name_to_key();
    let mut claude_key_blended_rate: HashMap<String, f64> = HashMap::new();
    let mut all_claude_rate_keys: HashSet<String> = claude_key_labels().into_keys().collect();
    for k in &filtered_claude.clean_claude_keys {
        all_claude_rate_keys.insert(k.clone());
    }
    for key in &all_claude_rate_keys {
        if let Some(p) = get_claude_price_with_custom(key, custom) {
            let rate =
                (0.15 * p.input + 0.08 * p.output + 0.70 * p.cache_read + 0.07 * p.cache_create)
                    / 1e6;
            claude_key_blended_rate.insert(key.clone(), rate);
        }
    }
    for (name, usage) in &filtered_claude.claude_model_usage {
        let cost = claude_model_cost.get(name).copied().unwrap_or(0.0);
        let total = model_usage_total(usage);
        if total == 0 {
            continue;
        }

        if let Some(key) = claude_name_to_key_map.get(name) {
            claude_key_blended_rate.insert(key.clone(), cost / total as f64);
            continue;
        }

        if name.eq_ignore_ascii_case("unknown") {
            claude_key_blended_rate.insert("unknown".to_string(), cost / total as f64);
        }
    }

    // Codex blended rates — iterate all known + runtime-discovered keys
    let mut codex_key_blended_rate: HashMap<String, f64> = HashMap::new();
    let mut all_codex_rate_keys: HashSet<String> = codex_key_labels().into_keys().collect();
    for k in &filtered_codex.clean_codex_keys {
        all_codex_rate_keys.insert(k.clone());
    }
    for key in &all_codex_rate_keys {
        if let Some(p) = get_codex_price_with_custom(key, custom) {
            let rate = (CODEX_INPUT_RATIO * p.input + (1.0 - CODEX_INPUT_RATIO) * p.output) / 1e6;
            codex_key_blended_rate.insert(key.clone(), rate);
        }
    }
    for (key, &(tokens, cost)) in &codex_agg.codex_cost_by_key {
        if tokens > 0 {
            codex_key_blended_rate.insert(key.clone(), cost / tokens as f64);
        }
    }

    let total_cost_estimated = codex_agg.codex_cost_estimated;

    // Codex cost
    let mut codex_total_cost: f64 = 0.0;
    let mut codex_model_cost: HashMap<String, f64> = HashMap::new();
    for item in &filtered_codex.codex_by_model {
        codex_model_cost.insert(item.model.clone(), item.cost);
        codex_total_cost += item.cost;
    }

    let total_cost = claude_total_cost + codex_total_cost;
    let claude_overall_rate = if claude_total_tokens > 0 {
        claude_total_cost / claude_total_tokens as f64
    } else {
        0.0
    };
    let codex_overall_rate = if codex_agg.codex_total_tokens > 0 {
        codex_total_cost / codex_agg.codex_total_tokens as f64
    } else {
        0.0
    };

    // Peak and average
    let mut combined_daily_map: HashMap<String, u64> = HashMap::new();
    for daily in &claude_daily_tokens {
        *combined_daily_map.entry(daily.date.clone()).or_insert(0) += daily.tokens;
    }
    for daily in &codex_agg.codex_daily {
        *combined_daily_map.entry(daily.date.clone()).or_insert(0) += daily.tokens;
    }
    let mut combined_peak_tokens: u64 = 0;
    let mut combined_peak_date = String::new();
    for (date, tokens) in &combined_daily_map {
        if *tokens > combined_peak_tokens {
            combined_peak_tokens = *tokens;
            combined_peak_date = date.clone();
        }
    }

    // Date range & active days
    let mut all_dates: Vec<&str> = Vec::new();
    for daily in &claude_daily_tokens {
        if !daily.date.is_empty() {
            all_dates.push(&daily.date);
        }
    }
    for daily in &codex_agg.codex_daily {
        if !daily.date.is_empty() {
            all_dates.push(&daily.date);
        }
    }
    let active_dates: HashSet<&str> = all_dates.iter().copied().collect();
    let active_days = active_dates.len() as u64;
    let avg_daily_tokens = if active_days > 0 {
        ((claude_total_tokens + codex_agg.codex_total_tokens) as f64 / active_days as f64).round()
    } else {
        0.0
    };

    all_dates.sort();
    all_dates.dedup();
    let min_date = all_dates
        .first()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "N/A".to_string());
    let max_date = all_dates
        .last()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "N/A".to_string());

    // Label maps
    let mut ckl = claude_key_labels();
    for k in &filtered_claude.clean_claude_keys {
        ckl.entry(k.clone())
            .or_insert_with(|| crate::pricing::friendly_claude_model(k));
    }
    let mut cxl = codex_key_labels();
    for k in &filtered_codex.clean_codex_keys {
        cxl.entry(k.clone())
            .or_insert_with(|| friendly_codex_model(k));
    }

    DashboardData {
        claude_daily: claude_agg.claude_daily,
        claude_daily_tokens,
        codex_daily: codex_agg.codex_daily,
        codex_daily_cost: codex_agg.codex_daily_cost,
        codex_by_model: filtered_codex.codex_by_model,
        codex_daily_by_model: filtered_codex.codex_daily_by_model,
        all_codex_model_keys: {
            let mut v: Vec<String> = filtered_codex.clean_codex_keys.into_iter().collect();
            v.sort();
            v
        },
        claude_model_tokens_daily: filtered_claude.claude_model_tokens_daily,
        claude_model_usage: filtered_claude.claude_model_usage,
        all_claude_model_keys: {
            let mut v: Vec<String> = filtered_claude.clean_claude_keys.into_iter().collect();
            v.sort();
            v
        },
        claude_hour_counts: claude_agg.claude_hour_counts,
        codex_hour_counts: codex_agg.codex_hour_counts,
        claude_total_tokens,
        claude_input_tokens,
        claude_output_tokens,
        claude_cache_tokens,
        codex_total_tokens: codex_agg.codex_total_tokens,
        codex_input_tokens: codex_agg.codex_input_tokens,
        codex_output_tokens: codex_agg.codex_output_tokens,
        codex_cached_tokens: codex_agg.codex_cached_tokens,
        codex_reasoning_tokens: codex_agg.codex_reasoning_tokens,
        codex_breakdown_available: codex_agg.codex_breakdown_available,
        codex_breakdown_estimated: codex_agg.codex_breakdown_estimated,
        codex_cost_estimated: codex_agg.codex_cost_estimated,
        codex_estimated_sessions: codex_agg.codex_estimated_sessions,
        codex_estimated_tokens: codex_agg.codex_estimated_tokens,
        codex_unpriced_tokens: codex_agg.codex_unpriced_tokens,
        codex_unpriced_sessions: codex_agg.codex_unpriced_sessions,
        codex_total_sessions: codex_agg.codex_total_sessions,
        cache_percent,
        combined_peak_tokens,
        combined_peak_date,
        avg_daily_tokens,
        active_days,
        min_date,
        max_date,
        has_claude_data,
        has_codex_data,
        claude_total_cost,
        codex_total_cost,
        total_cost,
        total_cost_estimated,
        claude_model_cost,
        codex_model_cost,
        claude_key_blended_rate,
        codex_key_blended_rate,
        claude_overall_rate,
        codex_overall_rate,
        claude_key_labels: ckl,
        codex_key_labels: cxl,
        warnings,
    }
}
