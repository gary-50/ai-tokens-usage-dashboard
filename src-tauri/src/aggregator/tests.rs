use super::*;
use super::helpers::*;
use super::claude::ClaudeAggResult;
use super::codex::CodexAggResult;
use super::filtering::{FilteredClaude, FilteredCodex};
use super::stats::compute_and_assemble;
use crate::pricing::CustomPricing;
use crate::types::*;
use std::collections::{HashMap, HashSet};

#[test]
fn empty_aggregation() {
    let model_cache: HashMap<String, CodexModelCacheEntry> = HashMap::new();
    let result = aggregate(None, None, &[], None, &model_cache, vec![], &CustomPricing::new());

    assert!(!result.has_claude_data);
    assert!(!result.has_codex_data);
    assert_eq!(result.claude_total_tokens, 0);
    assert_eq!(result.codex_total_tokens, 0);
    assert_eq!(result.codex_total_sessions, 0);
    assert_eq!(result.claude_input_tokens, 0);
    assert_eq!(result.claude_output_tokens, 0);
    assert_eq!(result.claude_cache_tokens, 0);
    assert_eq!(result.codex_input_tokens, 0);
    assert_eq!(result.codex_output_tokens, 0);
    assert_eq!(result.codex_cached_tokens, 0);
    assert_eq!(result.codex_reasoning_tokens, 0);
    assert!((result.claude_total_cost - 0.0).abs() < f64::EPSILON);
    assert!((result.codex_total_cost - 0.0).abs() < f64::EPSILON);
    assert!((result.total_cost - 0.0).abs() < f64::EPSILON);
    assert!((result.cache_percent - 0.0).abs() < f64::EPSILON);
    assert_eq!(result.combined_peak_tokens, 0);
    assert_eq!(result.combined_peak_date, "");
    assert!((result.avg_daily_tokens - 0.0).abs() < f64::EPSILON);
    assert_eq!(result.active_days, 0);
    assert_eq!(result.min_date, "N/A");
    assert_eq!(result.max_date, "N/A");
    assert!(result.claude_daily.is_empty());
    assert!(result.claude_daily_tokens.is_empty());
    assert!(result.codex_daily.is_empty());
    assert!(result.codex_by_model.is_empty());
}

#[test]
fn merge_model_usage_overlapping() {
    let mut jsonl: HashMap<String, ModelUsage> = HashMap::new();
    jsonl.insert(
        "model-a".to_string(),
        ModelUsage {
            input: 100,
            output: 50,
            cache_read: 30,
            cache_create: 10,
        },
    );
    jsonl.insert(
        "model-b".to_string(),
        ModelUsage {
            input: 200,
            output: 100,
            cache_read: 0,
            cache_create: 0,
        },
    );

    let mut cache: HashMap<String, ModelUsage> = HashMap::new();
    // model-a: cache has higher input and cache_read, but lower output
    cache.insert(
        "model-a".to_string(),
        ModelUsage {
            input: 150,
            output: 40,
            cache_read: 50,
            cache_create: 10,
        },
    );
    // model-c: only in cache
    cache.insert(
        "model-c".to_string(),
        ModelUsage {
            input: 300,
            output: 200,
            cache_read: 100,
            cache_create: 50,
        },
    );

    let result = merge_model_usage(Some(&jsonl), Some(&cache));

    // model-a: input should be max(100, 150) = 150 via delta
    let a = result.get("model-a").unwrap();
    assert_eq!(a.input, 150);
    assert_eq!(a.output, 50); // 50 > 40, no delta applied
    assert_eq!(a.cache_read, 50); // delta 50-30=20 added to 30
    assert_eq!(a.cache_create, 10); // equal, no delta

    // model-b: only in jsonl
    let b = result.get("model-b").unwrap();
    assert_eq!(b.input, 200);
    assert_eq!(b.output, 100);

    // model-c: only in cache
    let c = result.get("model-c").unwrap();
    assert_eq!(c.input, 300);
    assert_eq!(c.output, 200);
    assert_eq!(c.cache_read, 100);
    assert_eq!(c.cache_create, 50);
}

#[test]
fn merge_daily_overlapping_dates() {
    let jsonl = vec![
        {
            let mut m = HashMap::new();
            m.insert(
                "date".to_string(),
                serde_json::Value::String("2025-01-01".to_string()),
            );
            m.insert("model-a".to_string(), serde_json::Value::from(100));
            m.insert("model-b".to_string(), serde_json::Value::from(200));
            m
        },
        {
            let mut m = HashMap::new();
            m.insert(
                "date".to_string(),
                serde_json::Value::String("2025-01-02".to_string()),
            );
            m.insert("model-a".to_string(), serde_json::Value::from(50));
            m
        },
    ];

    let cache = vec![
        {
            let mut m = HashMap::new();
            m.insert(
                "date".to_string(),
                serde_json::Value::String("2025-01-01".to_string()),
            );
            // model-a: higher in cache -> delta applied
            m.insert("model-a".to_string(), serde_json::Value::from(150));
            // model-b: lower in cache -> no delta
            m.insert("model-b".to_string(), serde_json::Value::from(180));
            m
        },
        {
            // New date only in cache
            let mut m = HashMap::new();
            m.insert(
                "date".to_string(),
                serde_json::Value::String("2025-01-03".to_string()),
            );
            m.insert("model-c".to_string(), serde_json::Value::from(500));
            m
        },
    ];

    let result = merge_daily(&jsonl, &cache);

    assert_eq!(result.len(), 3);

    // Check sorted order
    assert_eq!(
        result[0].get("date").unwrap().as_str().unwrap(),
        "2025-01-01"
    );
    assert_eq!(
        result[1].get("date").unwrap().as_str().unwrap(),
        "2025-01-02"
    );
    assert_eq!(
        result[2].get("date").unwrap().as_str().unwrap(),
        "2025-01-03"
    );

    // 2025-01-01: model-a = 100 + delta(150-100)=50 -> 150
    let jan1_a = result[0]
        .get("model-a")
        .unwrap()
        .as_f64()
        .unwrap();
    assert!((jan1_a - 150.0).abs() < f64::EPSILON);

    // 2025-01-01: model-b = 200, cache=180 -> no delta, stays 200
    let jan1_b = result[0]
        .get("model-b")
        .unwrap()
        .as_f64()
        .unwrap();
    assert!((jan1_b - 200.0).abs() < f64::EPSILON);

    // 2025-01-02: model-a = 50 (only in jsonl)
    let jan2_a = result[1]
        .get("model-a")
        .unwrap()
        .as_f64()
        .unwrap();
    assert!((jan2_a - 50.0).abs() < f64::EPSILON);

    // 2025-01-03: model-c = 500 (only in cache)
    let jan3_c = result[2]
        .get("model-c")
        .unwrap()
        .as_f64()
        .unwrap();
    assert!((jan3_c - 500.0).abs() < f64::EPSILON);
}

#[test]
fn merge_daily_empty_inputs() {
    // Both empty
    let result = merge_daily(&[], &[]);
    assert!(result.is_empty());

    // Only jsonl
    let jsonl = vec![{
        let mut m = HashMap::new();
        m.insert(
            "date".to_string(),
            serde_json::Value::String("2025-01-01".to_string()),
        );
        m.insert("x".to_string(), serde_json::Value::from(10));
        m
    }];
    let result = merge_daily(&jsonl, &[]);
    assert_eq!(result.len(), 1);

    // Only cache
    let cache = vec![{
        let mut m = HashMap::new();
        m.insert(
            "date".to_string(),
            serde_json::Value::String("2025-02-01".to_string()),
        );
        m.insert("y".to_string(), serde_json::Value::from(20));
        m
    }];
    let result = merge_daily(&[], &cache);
    assert_eq!(result.len(), 1);
}

#[test]
fn normalize_breakdown_basic() {
    let entry = CodexModelCacheEntry {
        model: "test".to_string(),
        input: Some(1000),
        output: Some(500),
        cached: Some(200),
        reasoning: Some(100),
        ..Default::default()
    };
    let bd = normalize_codex_breakdown(&entry).unwrap();
    assert_eq!(bd.input, 1000);
    assert_eq!(bd.output, 500);
    assert_eq!(bd.cached, 200);
    assert_eq!(bd.reasoning, 100);
}

#[test]
fn normalize_breakdown_clamps() {
    let entry = CodexModelCacheEntry {
        model: "test".to_string(),
        input: Some(100),
        output: Some(50),
        cached: Some(999), // exceeds input
        reasoning: Some(999), // exceeds output
        ..Default::default()
    };
    let bd = normalize_codex_breakdown(&entry).unwrap();
    assert_eq!(bd.cached, 100); // clamped to input
    assert_eq!(bd.reasoning, 50); // clamped to output
}

#[test]
fn normalize_breakdown_none_when_no_input() {
    let entry = CodexModelCacheEntry {
        model: "test".to_string(),
        input: None,
        output: Some(500),
        ..Default::default()
    };
    assert!(normalize_codex_breakdown(&entry).is_none());
}

#[test]
fn claude_aggregation_keeps_unknown_tokens_and_drops_synthetic() {
    let claude_project_tokens = ClaudeProjectTokens {
        daily_model_tokens: vec![{
            let mut entry = HashMap::new();
            entry.insert(
                "date".to_string(),
                serde_json::Value::String("2025-03-01".to_string()),
            );
            entry.insert(
                "claude-sonnet-4-5".to_string(),
                serde_json::Value::from(100),
            );
            entry.insert("unknown".to_string(), serde_json::Value::from(25));
            entry.insert("synthetic-test".to_string(), serde_json::Value::from(9));
            entry
        }],
        model_usage: {
            let mut usage = HashMap::new();
            usage.insert(
                "Claude Sonnet 4.5".to_string(),
                ModelUsage {
                    input: 100,
                    output: 0,
                    cache_read: 0,
                    cache_create: 0,
                },
            );
            usage.insert(
                "Unknown".to_string(),
                ModelUsage {
                    input: 25,
                    output: 0,
                    cache_read: 0,
                    cache_create: 0,
                },
            );
            usage.insert(
                "synthetic-test".to_string(),
                ModelUsage {
                    input: 9,
                    output: 0,
                    cache_read: 0,
                    cache_create: 0,
                },
            );
            usage
        },
    };

    let model_cache: HashMap<String, CodexModelCacheEntry> = HashMap::new();
    let result = aggregate(None, Some(&claude_project_tokens), &[], None, &model_cache, vec![], &CustomPricing::new());

    assert_eq!(result.claude_total_tokens, 125);
    assert_eq!(result.claude_daily_tokens.len(), 1);
    assert_eq!(result.claude_daily_tokens[0].tokens, 125);
    assert!(result.all_claude_model_keys.contains(&"claude-sonnet-4-5".to_string()));
    assert!(result.all_claude_model_keys.contains(&"unknown".to_string()));
    assert!(!result
        .all_claude_model_keys
        .contains(&"synthetic-test".to_string()));
    assert!(result.claude_model_usage.contains_key("Unknown"));
    assert!(!result.claude_model_usage.contains_key("synthetic-test"));
    assert_eq!(
        result.claude_key_labels.get("unknown").map(String::as_str),
        Some("Unknown")
    );

    let day = &result.claude_model_tokens_daily[0];
    assert_eq!(day.get("unknown").and_then(|v| v.as_u64()), Some(25));
    assert!(day.get("synthetic-test").is_none());
}

#[test]
fn codex_threads_aggregation() {
    let mut model_cache: HashMap<String, CodexModelCacheEntry> = HashMap::new();
    model_cache.insert(
        "/path/to/session1".to_string(),
        CodexModelCacheEntry {
            model: "gpt-5-codex-2025-01-01".to_string(),
            input: Some(800),
            output: Some(200),
            cached: Some(100),
            reasoning: Some(50),
            ..Default::default()
        },
    );

    let threads = vec![
        CodexThread {
            date: "2025-03-01".to_string(),
            hour: "14".to_string(),
            rollout_path: "/path/to/session1".to_string(),
            tokens_used: 1000,
        },
        CodexThread {
            date: "2025-03-01".to_string(),
            hour: "15".to_string(),
            rollout_path: "/path/to/session2".to_string(),
            tokens_used: 500,
        },
    ];

    let result = aggregate(None, None, &[], Some(&threads), &model_cache, vec![], &CustomPricing::new());

    assert!(result.has_codex_data);
    assert!(!result.has_claude_data);
    assert_eq!(result.codex_total_sessions, 2);
    assert_eq!(result.codex_total_tokens, 1500);
    assert_eq!(result.codex_daily.len(), 1);
    assert_eq!(result.codex_daily[0].sess, 2);
    assert_eq!(result.codex_daily[0].tokens, 1500);
    assert!(result.all_codex_model_keys.contains(&"gpt-5-codex".to_string()));
    assert!(result.all_codex_model_keys.contains(&"unknown".to_string()));
    assert!(result
        .codex_by_model
        .iter()
        .any(|item| item.model == "Unknown" && item.tokens == 500));
    assert_eq!(
        result.codex_daily_by_model[0]
            .get("unknown")
            .and_then(|v| v.as_u64()),
        Some(500)
    );
    // Hour counts
    assert_eq!(*result.codex_hour_counts.get("14").unwrap_or(&0), 1);
    assert_eq!(*result.codex_hour_counts.get("15").unwrap_or(&0), 1);
}

#[test]
fn warnings_are_preserved_in_output() {
    let model_cache: HashMap<String, CodexModelCacheEntry> = HashMap::new();
    let warnings = vec!["Test warning".to_string(), "Another warning".to_string()];
    let result = aggregate(None, None, &[], None, &model_cache, warnings, &CustomPricing::new());
    assert_eq!(result.warnings.len(), 2);
    assert_eq!(result.warnings[0], "Test warning");
    assert_eq!(result.warnings[1], "Another warning");
}

// ---------------------------------------------------------------------------
// stats::compute_and_assemble tests
// ---------------------------------------------------------------------------

fn empty_claude_agg() -> ClaudeAggResult {
    ClaudeAggResult {
        claude_daily: vec![],
        claude_model_tokens_daily: vec![],
        claude_model_usage: HashMap::new(),
        claude_hour_counts: HashMap::new(),
    }
}

fn empty_filtered_claude() -> FilteredClaude {
    FilteredClaude {
        claude_model_usage: HashMap::new(),
        claude_model_tokens_daily: vec![],
        clean_claude_keys: HashSet::new(),
    }
}

fn empty_codex_agg() -> CodexAggResult {
    CodexAggResult {
        codex_daily: vec![],
        codex_daily_cost: vec![],
        codex_by_model: vec![],
        codex_daily_by_model: vec![],
        all_codex_model_keys: HashSet::new(),
        codex_hour_counts: HashMap::new(),
        codex_total_tokens: 0,
        codex_total_sessions: 0,
        codex_input_tokens: 0,
        codex_output_tokens: 0,
        codex_cached_tokens: 0,
        codex_reasoning_tokens: 0,
        codex_breakdown_available: false,
        codex_breakdown_estimated: false,
        codex_cost_estimated: false,
        codex_estimated_sessions: 0,
        codex_estimated_tokens: 0,
        codex_unpriced_tokens: 0,
        codex_unpriced_sessions: 0,
        codex_cost_by_key: HashMap::new(),
    }
}

fn empty_filtered_codex() -> FilteredCodex {
    FilteredCodex {
        codex_daily_by_model: vec![],
        codex_by_model: vec![],
        clean_codex_keys: HashSet::new(),
    }
}

#[test]
fn test_stats_empty_data() {
    let result = compute_and_assemble(
        empty_claude_agg(),
        empty_filtered_claude(),
        empty_codex_agg(),
        empty_filtered_codex(),
        false,
        false,
        vec![],
        &CustomPricing::new(),
    );

    assert_eq!(result.claude_total_tokens, 0);
    assert_eq!(result.claude_input_tokens, 0);
    assert_eq!(result.claude_output_tokens, 0);
    assert_eq!(result.claude_cache_tokens, 0);
    assert!((result.cache_percent - 0.0).abs() < f64::EPSILON);
    assert!((result.claude_total_cost - 0.0).abs() < f64::EPSILON);
    assert!((result.codex_total_cost - 0.0).abs() < f64::EPSILON);
    assert!((result.total_cost - 0.0).abs() < f64::EPSILON);
    assert_eq!(result.combined_peak_tokens, 0);
    assert_eq!(result.combined_peak_date, "");
    assert!((result.avg_daily_tokens - 0.0).abs() < f64::EPSILON);
    assert_eq!(result.active_days, 0);
    assert_eq!(result.min_date, "N/A");
    assert_eq!(result.max_date, "N/A");
    assert!(!result.has_claude_data);
    assert!(!result.has_codex_data);
    assert!(result.warnings.is_empty());
}

#[test]
fn test_stats_claude_token_totals() {
    let mut fc = empty_filtered_claude();
    fc.claude_model_usage.insert(
        "Claude Sonnet 4.5".to_string(),
        ModelUsage { input: 1000, output: 500, cache_read: 200, cache_create: 100 },
    );
    fc.claude_model_usage.insert(
        "Claude Opus 4.5".to_string(),
        ModelUsage { input: 2000, output: 1000, cache_read: 400, cache_create: 200 },
    );

    let result = compute_and_assemble(
        empty_claude_agg(),
        fc,
        empty_codex_agg(),
        empty_filtered_codex(),
        true,
        false,
        vec![],
        &CustomPricing::new(),
    );

    assert_eq!(result.claude_total_tokens, 5400);
    assert_eq!(result.claude_input_tokens, 3000);
    assert_eq!(result.claude_output_tokens, 1500);
    assert_eq!(result.claude_cache_tokens, 900);
}

#[test]
fn test_stats_cache_percent() {
    // With data: cache = 900, total = 5400 -> (900/5400*100).round() = 17.0
    let mut fc = empty_filtered_claude();
    fc.claude_model_usage.insert(
        "Claude Sonnet 4.5".to_string(),
        ModelUsage { input: 1000, output: 500, cache_read: 200, cache_create: 100 },
    );
    fc.claude_model_usage.insert(
        "Claude Opus 4.5".to_string(),
        ModelUsage { input: 2000, output: 1000, cache_read: 400, cache_create: 200 },
    );

    let result = compute_and_assemble(
        empty_claude_agg(),
        fc,
        empty_codex_agg(),
        empty_filtered_codex(),
        true,
        false,
        vec![],
        &CustomPricing::new(),
    );

    assert!((result.cache_percent - 17.0).abs() < f64::EPSILON);

    // With zero tokens: cache_percent should be 0
    let result_empty = compute_and_assemble(
        empty_claude_agg(),
        empty_filtered_claude(),
        empty_codex_agg(),
        empty_filtered_codex(),
        false,
        false,
        vec![],
        &CustomPricing::new(),
    );
    assert!((result_empty.cache_percent - 0.0).abs() < f64::EPSILON);
}

#[test]
fn test_stats_claude_cost() {
    let mut fc = empty_filtered_claude();
    // Claude Sonnet 4.5: input=3.00, output=15.00, cache_read=0.30, cache_create=3.75
    fc.claude_model_usage.insert(
        "Claude Sonnet 4.5".to_string(),
        ModelUsage { input: 1_000_000, output: 500_000, cache_read: 200_000, cache_create: 100_000 },
    );

    let result = compute_and_assemble(
        empty_claude_agg(),
        fc,
        empty_codex_agg(),
        empty_filtered_codex(),
        true,
        false,
        vec![],
        &CustomPricing::new(),
    );

    // Expected: (1M*3 + 500K*15 + 200K*0.30 + 100K*3.75) / 1M = 3 + 7.5 + 0.06 + 0.375 = 10.935
    assert!((result.claude_total_cost - 10.935).abs() < 1e-9);
    let model_cost = result.claude_model_cost.get("Claude Sonnet 4.5").copied().unwrap_or(0.0);
    assert!((model_cost - 10.935).abs() < 1e-9);
}

#[test]
fn test_stats_claude_blended_rates() {
    let mut fc = empty_filtered_claude();
    fc.claude_model_usage.insert(
        "Claude Sonnet 4.5".to_string(),
        ModelUsage { input: 1_000_000, output: 500_000, cache_read: 200_000, cache_create: 100_000 },
    );

    let result = compute_and_assemble(
        empty_claude_agg(),
        fc,
        empty_codex_agg(),
        empty_filtered_codex(),
        true,
        false,
        vec![],
        &CustomPricing::new(),
    );

    // "Claude Sonnet 4.5" -> key "claude-sonnet-4-5"
    // Actual blended rate = cost / total_tokens = 10.935 / 1_800_000
    let expected = 10.935 / 1_800_000.0;
    let actual = result.claude_key_blended_rate.get("claude-sonnet-4-5").copied().unwrap_or(0.0);
    assert!((actual - expected).abs() < 1e-12);
}

#[test]
fn test_stats_codex_blended_rates() {
    let mut codex_agg = empty_codex_agg();
    codex_agg.codex_cost_by_key.insert("gpt-5-codex".to_string(), (1_000_000, 3.0));

    let result = compute_and_assemble(
        empty_claude_agg(),
        empty_filtered_claude(),
        codex_agg,
        empty_filtered_codex(),
        false,
        true,
        vec![],
        &CustomPricing::new(),
    );

    // Actual rate overrides formula: 3.0 / 1_000_000
    let actual = result.codex_key_blended_rate.get("gpt-5-codex").copied().unwrap_or(0.0);
    assert!((actual - 3.0 / 1_000_000.0).abs() < 1e-15);

    // o4-mini should still have formula-based rate: (0.8*1.10 + 0.2*4.40) / 1e6
    let o4_rate = result.codex_key_blended_rate.get("o4-mini").copied().unwrap_or(0.0);
    let expected_o4 = (0.8 * 1.10 + 0.2 * 4.40) / 1e6;
    assert!((o4_rate - expected_o4).abs() < 1e-15);
}

#[test]
fn test_stats_peak_tokens_and_date() {
    let mut fc = empty_filtered_claude();
    fc.claude_model_tokens_daily = vec![
        {
            let mut m = HashMap::new();
            m.insert("date".to_string(), serde_json::Value::String("2025-01-01".to_string()));
            m.insert("claude-sonnet-4-5".to_string(), serde_json::Value::from(1000));
            m
        },
        {
            let mut m = HashMap::new();
            m.insert("date".to_string(), serde_json::Value::String("2025-01-02".to_string()));
            m.insert("claude-sonnet-4-5".to_string(), serde_json::Value::from(2000));
            m
        },
    ];

    let mut codex_agg = empty_codex_agg();
    codex_agg.codex_daily = vec![
        CodexDailyEntry { date: "2025-01-01".to_string(), sess: 1, tokens: 500 },
        CodexDailyEntry { date: "2025-01-03".to_string(), sess: 2, tokens: 3000 },
    ];

    let result = compute_and_assemble(
        empty_claude_agg(),
        fc,
        codex_agg,
        empty_filtered_codex(),
        true,
        true,
        vec![],
        &CustomPricing::new(),
    );

    // Combined: Jan 1 = 1000+500 = 1500, Jan 2 = 2000, Jan 3 = 3000
    assert_eq!(result.combined_peak_tokens, 3000);
    assert_eq!(result.combined_peak_date, "2025-01-03");
}

#[test]
fn test_stats_date_range_and_active_days() {
    let mut fc = empty_filtered_claude();
    fc.claude_model_tokens_daily = vec![
        {
            let mut m = HashMap::new();
            m.insert("date".to_string(), serde_json::Value::String("2025-01-02".to_string()));
            m.insert("model-a".to_string(), serde_json::Value::from(100));
            m
        },
    ];

    let mut codex_agg = empty_codex_agg();
    codex_agg.codex_daily = vec![
        CodexDailyEntry { date: "2025-01-01".to_string(), sess: 1, tokens: 50 },
        CodexDailyEntry { date: "2025-01-02".to_string(), sess: 1, tokens: 50 },
        CodexDailyEntry { date: "2025-01-05".to_string(), sess: 1, tokens: 50 },
    ];

    let result = compute_and_assemble(
        empty_claude_agg(),
        fc,
        codex_agg,
        empty_filtered_codex(),
        true,
        true,
        vec![],
        &CustomPricing::new(),
    );

    assert_eq!(result.min_date, "2025-01-01");
    assert_eq!(result.max_date, "2025-01-05");
    // Unique dates: Jan 1, 2, 5 => 3 active days
    assert_eq!(result.active_days, 3);
}

#[test]
fn test_stats_avg_daily_tokens() {
    let mut fc = empty_filtered_claude();
    fc.claude_model_usage.insert(
        "Claude Sonnet 4.5".to_string(),
        ModelUsage { input: 3000, output: 0, cache_read: 0, cache_create: 0 },
    );
    fc.claude_model_tokens_daily = vec![
        {
            let mut m = HashMap::new();
            m.insert("date".to_string(), serde_json::Value::String("2025-01-01".to_string()));
            m.insert("claude-sonnet-4-5".to_string(), serde_json::Value::from(1000));
            m
        },
        {
            let mut m = HashMap::new();
            m.insert("date".to_string(), serde_json::Value::String("2025-01-02".to_string()));
            m.insert("claude-sonnet-4-5".to_string(), serde_json::Value::from(2000));
            m
        },
    ];

    let mut codex_agg = empty_codex_agg();
    codex_agg.codex_total_tokens = 1500;
    codex_agg.codex_daily = vec![
        CodexDailyEntry { date: "2025-01-03".to_string(), sess: 1, tokens: 1500 },
    ];

    let result = compute_and_assemble(
        empty_claude_agg(),
        fc,
        codex_agg,
        empty_filtered_codex(),
        true,
        true,
        vec![],
        &CustomPricing::new(),
    );

    // Total = 3000 (claude) + 1500 (codex) = 4500, active_days = 3
    // avg = (4500 / 3.0).round() = 1500.0
    assert_eq!(result.active_days, 3);
    assert!((result.avg_daily_tokens - 1500.0).abs() < f64::EPSILON);
}

#[test]
fn test_stats_passthrough_and_warnings() {
    let mut claude_agg = empty_claude_agg();
    claude_agg.claude_daily = vec![
        DailyActivity { date: "2025-01-01".to_string(), msg: 5, sess: 2, tool: 3 },
    ];
    claude_agg.claude_hour_counts.insert("14".to_string(), 3);

    let mut codex_agg = empty_codex_agg();
    codex_agg.codex_hour_counts.insert("09".to_string(), 7);

    let mut fc = empty_filtered_claude();
    fc.clean_claude_keys.insert("claude-sonnet-4-5".to_string());
    fc.clean_claude_keys.insert("claude-opus-4-5".to_string());

    let mut fx = empty_filtered_codex();
    fx.clean_codex_keys.insert("gpt-5-codex".to_string());

    let warnings = vec!["warn1".to_string(), "warn2".to_string()];

    let result = compute_and_assemble(
        claude_agg,
        fc,
        codex_agg,
        fx,
        true,
        true,
        warnings,
        &CustomPricing::new(),
    );

    // Passthrough fields
    assert!(result.has_claude_data);
    assert!(result.has_codex_data);
    assert_eq!(result.warnings, vec!["warn1", "warn2"]);
    assert_eq!(result.claude_daily.len(), 1);
    assert_eq!(result.claude_daily[0].msg, 5);
    assert_eq!(*result.claude_hour_counts.get("14").unwrap(), 3);
    assert_eq!(*result.codex_hour_counts.get("09").unwrap(), 7);

    // Sorted model keys
    assert_eq!(result.all_claude_model_keys, vec!["claude-opus-4-5", "claude-sonnet-4-5"]);
    assert_eq!(result.all_codex_model_keys, vec!["gpt-5-codex"]);

    // Labels should include entries for all clean keys
    assert!(result.claude_key_labels.contains_key("claude-sonnet-4-5"));
    assert!(result.claude_key_labels.contains_key("claude-opus-4-5"));
    assert!(result.codex_key_labels.contains_key("gpt-5-codex"));
}
