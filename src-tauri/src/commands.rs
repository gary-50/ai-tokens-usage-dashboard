use std::collections::HashMap;
use std::sync::Arc;
use tauri::State;

use crate::aggregator;
use crate::cache::DashboardCache;
use crate::claude_reader;
use crate::codex_reader;
use crate::pricing::{
    AllPricingResponse, ClaudePrice, CodexPrice, CustomPricing, CustomPricingData,
};
use crate::types::DashboardData;

/// Compute fresh dashboard data from all sources (no cache).
pub fn compute_fresh_dashboard(custom: &CustomPricing) -> DashboardData {
    let mut warnings = Vec::new();

    let (claude_stats, w) = claude_reader::read_stats_cache();
    warnings.extend(w);

    let last_date = claude_stats
        .as_ref()
        .map(|s| s.last_computed_date.as_str())
        .unwrap_or("");

    let (recent_sessions, w) = claude_reader::read_recent_sessions(last_date);
    warnings.extend(w);

    let (claude_project_tokens, w) = claude_reader::read_project_tokens(None);
    warnings.extend(w);

    let (codex_threads, w) = codex_reader::read_codex_sqlite();
    warnings.extend(w);

    let (model_cache, w) = codex_reader::extract_model_cache(
        codex_threads.as_deref().unwrap_or(&[]),
        None,
    );
    warnings.extend(w);

    aggregator::aggregate(
        claude_stats.as_ref(),
        claude_project_tokens.as_ref(),
        &recent_sessions,
        codex_threads.as_deref(),
        &model_cache,
        warnings,
        custom,
    )
}

#[tauri::command]
pub fn get_dashboard_data(
    cache: State<'_, DashboardCache>,
    custom: State<'_, CustomPricing>,
) -> Result<Arc<DashboardData>, String> {
    if let Some(cached) = cache.get() {
        return Ok(cached);
    }

    let data = compute_fresh_dashboard(&custom);
    Ok(cache.set(data))
}

#[tauri::command]
pub fn get_all_pricing(
    custom: State<'_, CustomPricing>,
    cache: State<'_, DashboardCache>,
) -> Result<AllPricingResponse, String> {
    // Pull discovered model keys from cached dashboard data (if available)
    let (extra_claude, extra_codex) = if let Some(data) = cache.get() {
        (data.claude_key_labels.clone(), data.codex_key_labels.clone())
    } else {
        (HashMap::new(), HashMap::new())
    };
    Ok(custom.build_all_pricing_response(&extra_claude, &extra_codex))
}

#[tauri::command]
pub fn set_custom_pricing(
    claude: HashMap<String, ClaudePrice>,
    codex: HashMap<String, CodexPrice>,
    custom: State<'_, CustomPricing>,
    cache: State<'_, DashboardCache>,
) -> Result<(), String> {
    custom.set_data(CustomPricingData { claude, codex });
    custom.save_to_disk()?;
    cache.invalidate();
    Ok(())
}

#[tauri::command]
pub fn reset_pricing(
    custom: State<'_, CustomPricing>,
    cache: State<'_, DashboardCache>,
) -> Result<(), String> {
    custom.reset()?;
    cache.invalidate();
    Ok(())
}
