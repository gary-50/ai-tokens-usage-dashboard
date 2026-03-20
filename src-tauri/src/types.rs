use serde::Serialize;
use std::collections::HashMap;
use ts_rs::TS;

// ---------------------------------------------------------------------------
// Frontend-facing types (serialized as camelCase JSON)
// ---------------------------------------------------------------------------

/// Main payload returned to the frontend via Tauri command.
#[derive(Debug, Clone, Serialize, Default, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/types/bindings/")]
pub struct DashboardData {
    // Daily activity / token series
    pub claude_daily: Vec<DailyActivity>,
    pub claude_daily_tokens: Vec<DailyTokens>,
    pub codex_daily: Vec<CodexDailyEntry>,
    pub codex_daily_cost: Vec<DailyCost>,

    // Per-model breakdowns
    pub codex_by_model: Vec<CodexModelEntry>,
    /// Each entry has "date" plus dynamic model-key columns.
    #[ts(type = "Record<string, number | string>[]")]
    pub codex_daily_by_model: Vec<HashMap<String, serde_json::Value>>,
    pub all_codex_model_keys: Vec<String>,

    /// Each entry has "date" plus dynamic model-key columns.
    #[ts(type = "Record<string, number | string>[]")]
    pub claude_model_tokens_daily: Vec<HashMap<String, serde_json::Value>>,
    pub claude_model_usage: HashMap<String, ModelUsage>,
    pub all_claude_model_keys: Vec<String>,

    // Hour-of-day histograms (hour string "00".."23" -> count)
    #[ts(type = "Record<string, number>")]
    pub claude_hour_counts: HashMap<String, u64>,
    #[ts(type = "Record<string, number>")]
    pub codex_hour_counts: HashMap<String, u64>,

    // Claude aggregate token counts
    #[ts(type = "number")]
    pub claude_total_tokens: u64,
    #[ts(type = "number")]
    pub claude_input_tokens: u64,
    #[ts(type = "number")]
    pub claude_output_tokens: u64,
    #[ts(type = "number")]
    pub claude_cache_tokens: u64,

    // Codex aggregate token counts
    #[ts(type = "number")]
    pub codex_total_tokens: u64,
    #[ts(type = "number")]
    pub codex_input_tokens: u64,
    #[ts(type = "number")]
    pub codex_output_tokens: u64,
    #[ts(type = "number")]
    pub codex_cached_tokens: u64,
    #[ts(type = "number")]
    pub codex_reasoning_tokens: u64,

    // Codex breakdown / estimation flags
    pub codex_breakdown_available: bool,
    pub codex_breakdown_estimated: bool,
    pub codex_cost_estimated: bool,
    #[ts(type = "number")]
    pub codex_estimated_sessions: u64,
    #[ts(type = "number")]
    pub codex_estimated_tokens: u64,
    #[ts(type = "number")]
    pub codex_unpriced_tokens: u64,
    #[ts(type = "number")]
    pub codex_unpriced_sessions: u64,
    #[ts(type = "number")]
    pub codex_total_sessions: u64,

    // Summary stats
    pub cache_percent: f64,
    #[ts(type = "number")]
    pub combined_peak_tokens: u64,
    pub combined_peak_date: String,
    pub avg_daily_tokens: f64,
    #[ts(type = "number")]
    pub active_days: u64,

    // Date range
    pub min_date: String,
    pub max_date: String,

    // Data-available flags
    pub has_claude_data: bool,
    pub has_codex_data: bool,

    // Cost data
    pub claude_total_cost: f64,
    pub codex_total_cost: f64,
    pub total_cost: f64,
    pub total_cost_estimated: bool,
    #[ts(type = "Record<string, number>")]
    pub claude_model_cost: HashMap<String, f64>,
    #[ts(type = "Record<string, number>")]
    pub codex_model_cost: HashMap<String, f64>,
    #[ts(type = "Record<string, number>")]
    pub claude_key_blended_rate: HashMap<String, f64>,
    #[ts(type = "Record<string, number>")]
    pub codex_key_blended_rate: HashMap<String, f64>,
    pub claude_overall_rate: f64,
    pub codex_overall_rate: f64,

    // Model key -> friendly label maps
    #[ts(type = "Record<string, string>")]
    pub claude_key_labels: HashMap<String, String>,
    #[ts(type = "Record<string, string>")]
    pub codex_key_labels: HashMap<String, String>,

    // Non-fatal warnings collected during data loading
    pub warnings: Vec<String>,
}

/// One day of Claude activity counters.
#[derive(Debug, Clone, Serialize, Default, TS)]
#[ts(export, export_to = "../../src/types/bindings/")]
pub struct DailyActivity {
    pub date: String,
    #[ts(type = "number")]
    pub msg: u64,
    #[ts(type = "number")]
    pub sess: u64,
    #[ts(type = "number")]
    pub tool: u64,
}

/// One day of aggregate token count.
#[derive(Debug, Clone, Serialize, Default, TS)]
#[ts(export, export_to = "../../src/types/bindings/")]
pub struct DailyTokens {
    pub date: String,
    #[ts(type = "number")]
    pub tokens: u64,
}

/// One day of Codex activity.
#[derive(Debug, Clone, Serialize, Default, TS)]
#[ts(export, export_to = "../../src/types/bindings/")]
pub struct CodexDailyEntry {
    pub date: String,
    #[ts(type = "number")]
    pub sess: u64,
    #[ts(type = "number")]
    pub tokens: u64,
}

/// One day of cost data.
#[derive(Debug, Clone, Serialize, Default, TS)]
#[ts(export, export_to = "../../src/types/bindings/")]
pub struct DailyCost {
    pub date: String,
    pub cost: f64,
}

/// Codex per-model summary row.
#[derive(Debug, Clone, Serialize, Default, TS)]
#[ts(export, export_to = "../../src/types/bindings/")]
pub struct CodexModelEntry {
    pub model: String,
    #[ts(type = "number")]
    pub sessions: u64,
    #[ts(type = "number")]
    pub tokens: u64,
    pub cost: f64,
}

/// Per-model token breakdown (input / output / cache).
#[derive(Debug, Clone, Serialize, Default, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/types/bindings/")]
pub struct ModelUsage {
    #[ts(type = "number")]
    pub input: u64,
    #[ts(type = "number")]
    pub output: u64,
    #[ts(type = "number")]
    pub cache_read: u64,
    #[ts(type = "number")]
    pub cache_create: u64,
}

// ---------------------------------------------------------------------------
// Internal types (not serialized to frontend)
// ---------------------------------------------------------------------------

/// A single Codex thread row from SQLite.
#[derive(Debug, Clone, Default)]
pub struct CodexThread {
    /// Date string "YYYY-MM-DD"
    pub date: String,
    /// Hour string "00".."23"
    pub hour: String,
    /// Path to the rollout / session file
    pub rollout_path: String,
    /// Aggregate token count from the DB
    pub tokens_used: u64,
}

/// Cached model info for a Codex session file.
#[derive(Debug, Clone, Default)]
pub struct CodexModelCacheEntry {
    pub model: String,
    pub mtime_ms: f64,
    pub size: u64,
    pub scan_version: u32,
    /// Token breakdown fields (present when session file was parsed).
    pub input: Option<u64>,
    pub cached: Option<u64>,
    pub output: Option<u64>,
    pub reasoning: Option<u64>,
}

/// Aggregated Claude stats from stats-cache.json.
#[derive(Debug, Clone, Default)]
pub struct ClaudeStats {
    pub daily_activity: Vec<DailyActivity>,
    /// Each entry has "date" + model-key columns.
    pub daily_model_tokens: Vec<HashMap<String, serde_json::Value>>,
    pub model_usage: HashMap<String, ModelUsage>,
    pub hour_counts: HashMap<String, u64>,
    pub last_computed_date: String,
}

/// Token data parsed from Claude project JSONL files.
#[derive(Debug, Clone, Default)]
pub struct ClaudeProjectTokens {
    /// Each entry has "date" + model-key columns.
    pub daily_model_tokens: Vec<HashMap<String, serde_json::Value>>,
    pub model_usage: HashMap<String, ModelUsage>,
}
