use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, RwLock};

// ---------------------------------------------------------------------------
// Price-per-million-token structs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ClaudePrice {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_create: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CodexPrice {
    pub input: f64,
    pub cached_input: f64,
    pub output: f64,
}

// ---------------------------------------------------------------------------
// Pricing tables
// ---------------------------------------------------------------------------

/// When Codex JSONL breakdown is missing, fall back to 80% input / 20% output.
pub const CODEX_INPUT_RATIO: f64 = 0.8;

static CLAUDE_PRICING: LazyLock<HashMap<&'static str, ClaudePrice>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    let price = |input, output, cache_read, cache_create| ClaudePrice {
        input,
        output,
        cache_read,
        cache_create,
    };
    map.insert("claude-opus-4-5", price(5.00, 25.00, 0.50, 6.25));
    map.insert("opus-4-5-thinking", price(5.00, 25.00, 0.50, 6.25));
    map.insert("claude-sonnet-4-5", price(3.00, 15.00, 0.30, 3.75));
    map.insert("sonnet-4-5-thinking", price(3.00, 15.00, 0.30, 3.75));
    map.insert("claude-haiku-4-5", price(1.00, 5.00, 0.10, 1.25));
    map.insert("claude-opus-4-6", price(5.00, 25.00, 0.50, 6.25));
    map.insert("opus-4-6-thinking", price(5.00, 25.00, 0.50, 6.25));
    map.insert("claude-sonnet-4-6", price(3.00, 15.00, 0.30, 3.75));
    map.insert("sonnet-4-6-thinking", price(3.00, 15.00, 0.30, 3.75));
    map.insert("claude-haiku-4-6", price(1.00, 5.00, 0.10, 1.25));
    map.insert("glm-4.7", price(0.38, 1.70, 0.038, 0.475));
    map.insert("minimax", price(0.27, 0.95, 0.027, 0.3375));
    map
});

static CODEX_PRICING: LazyLock<HashMap<&'static str, CodexPrice>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    let price = |input, cached_input, output| CodexPrice {
        input,
        cached_input,
        output,
    };
    map.insert("gpt-5-codex", price(1.25, 0.125, 10.00));
    map.insert("gpt-5.1", price(1.25, 0.125, 10.00));
    map.insert("gpt-5.1-codex", price(1.25, 0.125, 10.00));
    map.insert("gpt-5.1-codex-max", price(1.25, 0.125, 10.00));
    map.insert("gpt-5.2", price(1.75, 0.175, 14.00));
    map.insert("gpt-5.2-codex", price(1.75, 0.175, 14.00));
    map.insert("gpt-5.3-codex", price(1.75, 0.175, 14.00));
    map.insert("gpt-5.4", price(2.50, 0.25, 15.00));
    map.insert("o3", price(2.00, 0.50, 8.00));
    map.insert("o4-mini", price(1.10, 0.275, 4.40));
    map
});

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct CustomPricingData {
    #[serde(default)]
    pub claude: HashMap<String, ClaudePrice>,
    #[serde(default)]
    pub codex: HashMap<String, CodexPrice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllPricingResponse {
    pub claude: Vec<ClaudePricingEntry>,
    pub codex: Vec<CodexPricingEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaudePricingEntry {
    pub key: String,
    pub label: String,
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_create: f64,
    pub is_custom: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodexPricingEntry {
    pub key: String,
    pub label: String,
    pub input: f64,
    pub cached_input: f64,
    pub output: f64,
    pub is_custom: bool,
}

pub struct CustomPricing {
    data: RwLock<CustomPricingData>,
}

impl CustomPricing {
    pub fn new() -> Self {
        let data = Self::load_from_disk().unwrap_or_default();
        Self {
            data: RwLock::new(data),
        }
    }

    fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("usage-dashboard").join("pricing.json"))
    }

    fn load_from_disk() -> Option<CustomPricingData> {
        let path = Self::config_path()?;
        let content = std::fs::read_to_string(&path).ok()?;
        serde_json::from_str(&content).ok()
    }

    pub fn save_to_disk(&self) -> Result<(), String> {
        let path = Self::config_path().ok_or("Cannot determine config directory")?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {e}"))?;
        }
        let guard = self.data.read().map_err(|e| format!("Lock error: {e}"))?;
        let json = serde_json::to_string_pretty(&*guard).map_err(|e| format!("Serialize error: {e}"))?;
        std::fs::write(&path, json).map_err(|e| format!("Write error: {e}"))
    }

    pub fn get_data(&self) -> CustomPricingData {
        self.data.read().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn set_data(&self, new_data: CustomPricingData) {
        if let Ok(mut guard) = self.data.write() {
            *guard = new_data;
        }
    }

    pub fn get_claude_override(&self, key: &str) -> Option<ClaudePrice> {
        self.data.read().ok()?.claude.get(key).copied()
    }

    pub fn get_codex_override(&self, key: &str) -> Option<CodexPrice> {
        self.data.read().ok()?.codex.get(key).copied()
    }

    /// Build the full pricing response.
    /// `extra_claude_keys` / `extra_codex_keys` are model keys discovered at
    /// runtime (from dashboard data) that may not exist in the hardcoded tables.
    /// They will appear with price 0 so the user can fill them in.
    pub fn build_all_pricing_response(
        &self,
        extra_claude_keys: &HashMap<String, String>,
        extra_codex_keys: &HashMap<String, String>,
    ) -> AllPricingResponse {
        let custom_data = self.get_data();

        // Merge known keys with runtime-discovered keys AND custom-only keys
        let mut all_claude: HashMap<String, String> = claude_key_labels();
        for (k, v) in extra_claude_keys {
            all_claude.entry(k.clone()).or_insert_with(|| v.clone());
        }
        for k in custom_data.claude.keys() {
            all_claude.entry(k.clone()).or_insert_with(|| friendly_claude_model(k));
        }

        let mut claude_entries: Vec<ClaudePricingEntry> = Vec::new();
        for (key, label) in &all_claude {
            let (price, is_custom) = if let Some(cp) = custom_data.claude.get(key) {
                (*cp, true)
            } else if let Some(dp) = claude_pricing().get(key.as_str()) {
                (*dp, false)
            } else {
                // Unknown model — show with zero prices so user can set them
                (ClaudePrice { input: 0.0, output: 0.0, cache_read: 0.0, cache_create: 0.0 }, false)
            };
            claude_entries.push(ClaudePricingEntry {
                key: key.clone(),
                label: label.clone(),
                input: price.input,
                output: price.output,
                cache_read: price.cache_read,
                cache_create: price.cache_create,
                is_custom,
            });
        }
        claude_entries.sort_by(|a, b| a.label.cmp(&b.label));

        let mut all_codex: HashMap<String, String> = codex_key_labels();
        for (k, v) in extra_codex_keys {
            all_codex.entry(k.clone()).or_insert_with(|| v.clone());
        }
        for k in custom_data.codex.keys() {
            all_codex.entry(k.clone()).or_insert_with(|| friendly_codex_model(k));
        }

        let mut codex_entries: Vec<CodexPricingEntry> = Vec::new();
        for (key, label) in &all_codex {
            let (price, is_custom) = if let Some(cp) = custom_data.codex.get(key) {
                (*cp, true)
            } else if let Some(dp) = codex_pricing().get(key.as_str()) {
                (*dp, false)
            } else {
                (CodexPrice { input: 0.0, cached_input: 0.0, output: 0.0 }, false)
            };
            codex_entries.push(CodexPricingEntry {
                key: key.clone(),
                label: label.clone(),
                input: price.input,
                cached_input: price.cached_input,
                output: price.output,
                is_custom,
            });
        }
        codex_entries.sort_by(|a, b| a.label.cmp(&b.label));

        AllPricingResponse {
            claude: claude_entries,
            codex: codex_entries,
        }
    }

    pub fn reset(&self) -> Result<(), String> {
        if let Ok(mut guard) = self.data.write() {
            *guard = CustomPricingData::default();
        }
        if let Some(path) = Self::config_path() {
            if path.exists() {
                std::fs::remove_file(&path).map_err(|e| format!("Failed to delete config: {e}"))?;
            }
        }
        Ok(())
    }
}

pub fn claude_pricing() -> &'static HashMap<&'static str, ClaudePrice> {
    &CLAUDE_PRICING
}

pub fn codex_pricing() -> &'static HashMap<&'static str, CodexPrice> {
    &CODEX_PRICING
}

// ---------------------------------------------------------------------------
// Model classification — Claude
// ---------------------------------------------------------------------------

/// Classify a raw Claude model string into (key, friendly_name).
pub fn classify_claude_model(raw: &str) -> (String, String) {
    if raw.trim().is_empty() || raw.eq_ignore_ascii_case("unknown") {
        return ("unknown".to_string(), "Unknown".to_string());
    }

    let r = raw.to_lowercase();
    let v = if r.contains("4-6") || r.contains("4.6") || r.contains("4_6") {
        "4-6"
    } else {
        "4-5"
    };
    let vd = v.replace('-', ".");

    if r.contains("opus") && r.contains("think") {
        return (format!("opus-{v}-thinking"), format!("Opus {vd} Thinking"));
    }
    if r.contains("opus") {
        return (format!("claude-opus-{v}"), format!("Claude Opus {vd}"));
    }
    if r.contains("sonnet") && r.contains("think") {
        return (
            format!("sonnet-{v}-thinking"),
            format!("Sonnet {vd} Thinking"),
        );
    }
    if r.contains("sonnet") {
        return (format!("claude-sonnet-{v}"), format!("Claude Sonnet {vd}"));
    }
    if r.contains("haiku") {
        return (format!("claude-haiku-{v}"), format!("Claude Haiku {vd}"));
    }
    if r.contains("glm") {
        return ("glm-4.7".to_string(), "GLM-4.7".to_string());
    }
    if r.contains("minimax") || r.contains("m2") {
        return ("minimax".to_string(), "Minimax M2.1".to_string());
    }
    (raw.to_string(), raw.to_string())
}

/// Return only the normalized key for a Claude model string.
pub fn normalize_claude_model(raw: &str) -> String {
    classify_claude_model(raw).0
}

/// Return only the friendly display name for a Claude model string.
pub fn friendly_claude_model(raw: &str) -> String {
    classify_claude_model(raw).1
}

// ---------------------------------------------------------------------------
// Model classification — Codex / OpenAI
// ---------------------------------------------------------------------------

/// Classify a raw Codex/OpenAI model string into (key, friendly_name).
pub fn classify_codex_model(raw: &str) -> (String, String) {
    if raw.is_empty() || raw == "unknown" {
        return ("unknown".to_string(), "Unknown".to_string());
    }
    let r = raw.to_lowercase();
    if r.contains("5.4") {
        return ("gpt-5.4".to_string(), "GPT-5.4".to_string());
    }
    if r.contains("5.3") && r.contains("codex") {
        return ("gpt-5.3-codex".to_string(), "GPT-5.3 Codex".to_string());
    }
    if r.contains("5.2") && r.contains("codex") {
        return ("gpt-5.2-codex".to_string(), "GPT-5.2 Codex".to_string());
    }
    if r.contains("5.2") {
        return ("gpt-5.2".to_string(), "GPT-5.2".to_string());
    }
    if r.contains("5.1") && r.contains("max") {
        return (
            "gpt-5.1-codex-max".to_string(),
            "GPT-5.1 Codex Max".to_string(),
        );
    }
    if r.contains("5.1") && r.contains("codex") {
        return ("gpt-5.1-codex".to_string(), "GPT-5.1 Codex".to_string());
    }
    if r.contains("5.1") {
        return ("gpt-5.1".to_string(), "GPT-5.1".to_string());
    }
    if r.contains('5') && r.contains("codex") {
        return ("gpt-5-codex".to_string(), "GPT-5 Codex".to_string());
    }
    if r.contains("o3") {
        return ("o3".to_string(), "o3".to_string());
    }
    if r.contains("o4-mini") {
        return ("o4-mini".to_string(), "o4-mini".to_string());
    }
    let key: String = r
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    (key, raw.to_string())
}

/// Return only the normalized key for a Codex model string.
pub fn codex_model_key(raw: &str) -> String {
    classify_codex_model(raw).0
}

/// Return only the friendly display name for a Codex model string.
pub fn friendly_codex_model(raw: &str) -> String {
    classify_codex_model(raw).1
}

// ---------------------------------------------------------------------------
// Key-label maps
// ---------------------------------------------------------------------------

static CLAUDE_KEY_LABELS: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    let keys = [
        "claude-opus-4-5",
        "opus-4-5-thinking",
        "claude-sonnet-4-5",
        "sonnet-4-5-thinking",
        "claude-haiku-4-5",
        "claude-opus-4-6",
        "opus-4-6-thinking",
        "claude-sonnet-4-6",
        "sonnet-4-6-thinking",
        "claude-haiku-4-6",
        "glm-4.7",
        "minimax",
    ];
    keys.iter()
        .map(|key| (key.to_string(), friendly_claude_model(key)))
        .collect()
});

static CODEX_KEY_LABELS: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    codex_pricing()
        .keys()
        .map(|key| (key.to_string(), friendly_codex_model(key)))
        .collect()
});

static CLAUDE_NAME_TO_KEY: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    CLAUDE_KEY_LABELS
        .iter()
        .map(|(key, value)| (value.clone(), key.clone()))
        .collect()
});

static CODEX_NAME_TO_KEY: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    CODEX_KEY_LABELS
        .iter()
        .map(|(key, value)| (value.clone(), key.clone()))
        .collect()
});

/// All known Claude model keys mapped to their friendly display names.
pub fn claude_key_labels() -> HashMap<String, String> {
    CLAUDE_KEY_LABELS.clone()
}

/// All known Codex model keys mapped to their friendly display names.
pub fn codex_key_labels() -> HashMap<String, String> {
    CODEX_KEY_LABELS.clone()
}

/// Reverse map: Claude friendly name -> model key.
pub fn claude_name_to_key() -> &'static HashMap<String, String> {
    &CLAUDE_NAME_TO_KEY
}

/// Reverse map: Codex friendly name -> model key.
pub fn codex_name_to_key() -> &'static HashMap<String, String> {
    &CODEX_NAME_TO_KEY
}

// ---------------------------------------------------------------------------
// Price lookups
// ---------------------------------------------------------------------------

/// Look up Claude pricing by model key or friendly name.
pub fn get_claude_price(key_or_name: &str) -> Option<ClaudePrice> {
    if let Some(&price) = claude_pricing().get(key_or_name) {
        return Some(price);
    }

    let key = claude_name_to_key().get(key_or_name)?;
    claude_pricing().get(key.as_str()).copied()
}

/// Look up Codex/OpenAI pricing by model key or friendly name.
pub fn get_codex_price(key_or_name: &str) -> Option<CodexPrice> {
    if let Some(&price) = codex_pricing().get(key_or_name) {
        return Some(price);
    }

    let key = codex_name_to_key().get(key_or_name)?;
    codex_pricing().get(key.as_str()).copied()
}

/// Look up Claude pricing, checking custom overrides first.
///
/// Resolves `key_or_name` through multiple paths:
/// 1. Direct custom override lookup
/// 2. Static name→key map, then custom override
/// 3. `classify_claude_model` normalization, then custom override (handles runtime models)
/// 4. Fall back to hardcoded defaults
pub fn get_claude_price_with_custom(key_or_name: &str, custom: &CustomPricing) -> Option<ClaudePrice> {
    // 1. Direct key match in custom overrides
    if let Some(price) = custom.get_claude_override(key_or_name) {
        return Some(price);
    }
    // 2. Static name→key reverse map
    if let Some(key) = claude_name_to_key().get(key_or_name) {
        if let Some(price) = custom.get_claude_override(key) {
            return Some(price);
        }
    }
    // 3. Dynamic classification (handles runtime-discovered models not in static maps)
    let (normalized_key, _) = classify_claude_model(key_or_name);
    if normalized_key != key_or_name {
        if let Some(price) = custom.get_claude_override(&normalized_key) {
            return Some(price);
        }
    }
    // 4. Hardcoded defaults
    get_claude_price(key_or_name)
}

/// Look up Codex pricing, checking custom overrides first.
pub fn get_codex_price_with_custom(key_or_name: &str, custom: &CustomPricing) -> Option<CodexPrice> {
    if let Some(price) = custom.get_codex_override(key_or_name) {
        return Some(price);
    }
    if let Some(key) = codex_name_to_key().get(key_or_name) {
        if let Some(price) = custom.get_codex_override(key) {
            return Some(price);
        }
    }
    get_codex_price(key_or_name)
}

// ---------------------------------------------------------------------------
// Cost calculation
// ---------------------------------------------------------------------------

/// Exact Claude cost from per-category token counts (returns USD).
pub fn calc_claude_cost(
    key_or_name: &str,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_create: u64,
) -> f64 {
    match get_claude_price(key_or_name) {
        Some(price) => {
            (input as f64 * price.input
                + output as f64 * price.output
                + cache_read as f64 * price.cache_read
                + cache_create as f64 * price.cache_create)
                / 1_000_000.0
        }
        None => 0.0,
    }
}

/// Exact Codex/OpenAI cost from usage breakdown (returns USD).
pub fn calc_codex_cost_from_breakdown(
    key_or_name: &str,
    input: u64,
    output: u64,
    cached_input: u64,
) -> f64 {
    match get_codex_price(key_or_name) {
        Some(price) => {
            let safe_input = input as f64;
            let safe_output = output as f64;
            let safe_cached = (cached_input as f64).min(safe_input).max(0.0);
            let uncached = safe_input - safe_cached;
            (uncached * price.input + safe_cached * price.cached_input + safe_output * price.output)
                / 1_000_000.0
        }
        None => 0.0,
    }
}

/// Estimated Codex/OpenAI cost from aggregate token count (returns USD).
pub fn calc_codex_cost_estimate(key_or_name: &str, total_tokens: u64) -> f64 {
    match get_codex_price(key_or_name) {
        Some(price) => {
            let blended = CODEX_INPUT_RATIO * price.input + (1.0 - CODEX_INPUT_RATIO) * price.output;
            total_tokens as f64 * blended / 1_000_000.0
        }
        None => 0.0,
    }
}

/// Exact Claude cost using custom pricing overlay.
pub fn calc_claude_cost_custom(
    key_or_name: &str,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_create: u64,
    custom: &CustomPricing,
) -> f64 {
    match get_claude_price_with_custom(key_or_name, custom) {
        Some(price) => {
            (input as f64 * price.input
                + output as f64 * price.output
                + cache_read as f64 * price.cache_read
                + cache_create as f64 * price.cache_create)
                / 1_000_000.0
        }
        None => 0.0,
    }
}

/// Exact Codex cost from breakdown using custom pricing overlay.
pub fn calc_codex_cost_from_breakdown_custom(
    key_or_name: &str,
    input: u64,
    output: u64,
    cached_input: u64,
    custom: &CustomPricing,
) -> f64 {
    match get_codex_price_with_custom(key_or_name, custom) {
        Some(price) => {
            let safe_input = input as f64;
            let safe_output = output as f64;
            let safe_cached = (cached_input as f64).min(safe_input).max(0.0);
            let uncached = safe_input - safe_cached;
            (uncached * price.input + safe_cached * price.cached_input + safe_output * price.output)
                / 1_000_000.0
        }
        None => 0.0,
    }
}

/// Estimated Codex cost using custom pricing overlay.
pub fn calc_codex_cost_estimate_custom(key_or_name: &str, total_tokens: u64, custom: &CustomPricing) -> f64 {
    match get_codex_price_with_custom(key_or_name, custom) {
        Some(price) => {
            let blended = CODEX_INPUT_RATIO * price.input + (1.0 - CODEX_INPUT_RATIO) * price.output;
            total_tokens as f64 * blended / 1_000_000.0
        }
        None => 0.0,
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_claude_opus_45() {
        let (key, name) = classify_claude_model("claude-opus-4-5-20250514");
        assert_eq!(key, "claude-opus-4-5");
        assert_eq!(name, "Claude Opus 4.5");
    }

    #[test]
    fn classify_claude_opus_46_thinking() {
        let (key, name) = classify_claude_model("Claude Opus 4.6 Thinking");
        assert_eq!(key, "opus-4-6-thinking");
        assert_eq!(name, "Opus 4.6 Thinking");
    }

    #[test]
    fn classify_claude_sonnet_45() {
        let (key, name) = classify_claude_model("claude-sonnet-4-5-20250514");
        assert_eq!(key, "claude-sonnet-4-5");
        assert_eq!(name, "Claude Sonnet 4.5");
    }

    #[test]
    fn classify_claude_haiku_46() {
        let (key, name) = classify_claude_model("claude-haiku-4.6");
        assert_eq!(key, "claude-haiku-4-6");
        assert_eq!(name, "Claude Haiku 4.6");
    }

    #[test]
    fn classify_claude_glm() {
        let (key, name) = classify_claude_model("GLM-4.7-something");
        assert_eq!(key, "glm-4.7");
        assert_eq!(name, "GLM-4.7");
    }

    #[test]
    fn classify_claude_minimax() {
        let (key, name) = classify_claude_model("minimax-m2-latest");
        assert_eq!(key, "minimax");
        assert_eq!(name, "Minimax M2.1");
    }

    #[test]
    fn classify_claude_unknown() {
        let (key, name) = classify_claude_model("some-random-model");
        assert_eq!(key, "some-random-model");
        assert_eq!(name, "some-random-model");
    }

    #[test]
    fn classify_claude_explicit_unknown() {
        let (key, name) = classify_claude_model("unknown");
        assert_eq!(key, "unknown");
        assert_eq!(name, "Unknown");
    }

    #[test]
    fn classify_codex_gpt5_codex() {
        let (key, name) = classify_codex_model("gpt-5-codex-2025-01-01");
        assert_eq!(key, "gpt-5-codex");
        assert_eq!(name, "GPT-5 Codex");
    }

    #[test]
    fn classify_codex_gpt51_max() {
        let (key, name) = classify_codex_model("gpt-5.1-codex-max-latest");
        assert_eq!(key, "gpt-5.1-codex-max");
        assert_eq!(name, "GPT-5.1 Codex Max");
    }

    #[test]
    fn classify_codex_gpt54() {
        let (key, name) = classify_codex_model("gpt-5.4-preview");
        assert_eq!(key, "gpt-5.4");
        assert_eq!(name, "GPT-5.4");
    }

    #[test]
    fn classify_codex_o3() {
        let (key, name) = classify_codex_model("o3-2025-04-16");
        assert_eq!(key, "o3");
        assert_eq!(name, "o3");
    }

    #[test]
    fn classify_codex_o4_mini() {
        let (key, name) = classify_codex_model("o4-mini-2025-04-16");
        assert_eq!(key, "o4-mini");
        assert_eq!(name, "o4-mini");
    }

    #[test]
    fn classify_codex_unknown() {
        let (key, name) = classify_codex_model("unknown");
        assert_eq!(key, "unknown");
        assert_eq!(name, "Unknown");
    }

    #[test]
    fn classify_codex_empty() {
        let (key, name) = classify_codex_model("");
        assert_eq!(key, "unknown");
        assert_eq!(name, "Unknown");
    }

    #[test]
    fn claude_cost_opus() {
        let cost = calc_claude_cost("claude-opus-4-5", 1_000_000, 500_000, 200_000, 100_000);
        assert!((cost - 18.225).abs() < 1e-9);
    }

    #[test]
    fn claude_cost_by_friendly_name() {
        let cost = calc_claude_cost("Claude Opus 4.5", 1_000_000, 0, 0, 0);
        assert!((cost - 5.0).abs() < 1e-9);
    }

    #[test]
    fn claude_cost_unknown_model() {
        let cost = calc_claude_cost("totally-unknown-model", 1_000_000, 500_000, 0, 0);
        assert_eq!(cost, 0.0);
    }

    #[test]
    fn codex_cost_breakdown() {
        let cost = calc_codex_cost_from_breakdown("gpt-5-codex", 800_000, 200_000, 300_000);
        assert!((cost - 2.6625).abs() < 1e-9);
    }

    #[test]
    fn codex_cost_breakdown_cached_exceeds_input() {
        let cost = calc_codex_cost_from_breakdown("gpt-5-codex", 100_000, 200_000, 500_000);
        assert!((cost - 2.0125).abs() < 1e-9);
    }

    #[test]
    fn codex_cost_breakdown_unknown() {
        let cost = calc_codex_cost_from_breakdown("nonexistent", 100_000, 100_000, 0);
        assert_eq!(cost, 0.0);
    }

    #[test]
    fn codex_cost_estimate() {
        let cost = calc_codex_cost_estimate("gpt-5-codex", 1_000_000);
        assert!((cost - 3.0).abs() < 1e-9);
    }

    #[test]
    fn codex_cost_estimate_unknown() {
        let cost = calc_codex_cost_estimate("nonexistent", 1_000_000);
        assert_eq!(cost, 0.0);
    }

    #[test]
    fn claude_key_labels_complete() {
        let labels = claude_key_labels();
        assert_eq!(labels.get("claude-opus-4-5").unwrap(), "Claude Opus 4.5");
        assert_eq!(labels.get("opus-4-5-thinking").unwrap(), "Opus 4.5 Thinking");
        assert_eq!(labels.get("claude-sonnet-4-6").unwrap(), "Claude Sonnet 4.6");
        assert_eq!(labels.get("glm-4.7").unwrap(), "GLM-4.7");
        assert_eq!(labels.get("minimax").unwrap(), "Minimax M2.1");
        assert_eq!(labels.len(), 12);
    }

    #[test]
    fn claude_name_to_key_reverse() {
        let map = claude_name_to_key();
        assert_eq!(map.get("Claude Opus 4.5").unwrap(), "claude-opus-4-5");
        assert_eq!(map.get("Opus 4.6 Thinking").unwrap(), "opus-4-6-thinking");
    }

    #[test]
    fn codex_name_to_key_reverse() {
        let map = codex_name_to_key();
        assert_eq!(map.get("GPT-5 Codex").unwrap(), "gpt-5-codex");
        assert_eq!(map.get("o3").unwrap(), "o3");
    }

    #[test]
    fn get_claude_price_by_key() {
        let price = get_claude_price("claude-sonnet-4-5").unwrap();
        assert!((price.input - 3.0).abs() < 1e-9);
        assert!((price.output - 15.0).abs() < 1e-9);
    }

    #[test]
    fn get_claude_price_by_name() {
        let price = get_claude_price("Claude Sonnet 4.5").unwrap();
        assert!((price.input - 3.0).abs() < 1e-9);
    }

    #[test]
    fn get_claude_price_missing() {
        assert!(get_claude_price("nonexistent").is_none());
    }

    #[test]
    fn get_codex_price_by_key() {
        let price = get_codex_price("o4-mini").unwrap();
        assert!((price.input - 1.10).abs() < 1e-9);
        assert!((price.output - 4.40).abs() < 1e-9);
    }

    #[test]
    fn get_codex_price_by_name() {
        let price = get_codex_price("o4-mini").unwrap();
        assert!((price.cached_input - 0.275).abs() < 1e-9);
    }

    #[test]
    fn get_codex_price_missing() {
        assert!(get_codex_price("nonexistent").is_none());
    }
}
