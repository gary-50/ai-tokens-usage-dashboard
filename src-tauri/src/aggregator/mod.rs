mod helpers;
mod claude;
mod codex;
mod filtering;
mod stats;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use crate::pricing::CustomPricing;
use crate::types::{
    ClaudeProjectTokens, ClaudeStats, CodexModelCacheEntry, CodexThread, DailyActivity,
    DashboardData,
};

pub fn aggregate(
    claude_stats: Option<&ClaudeStats>,
    claude_project_tokens: Option<&ClaudeProjectTokens>,
    recent_sessions: &[DailyActivity],
    codex_threads: Option<&[CodexThread]>,
    model_cache: &HashMap<String, CodexModelCacheEntry>,
    warnings: Vec<String>,
    custom: &CustomPricing,
) -> DashboardData {
    let claude_result = claude::aggregate_claude(claude_stats, claude_project_tokens, recent_sessions);
    let codex_result = codex::aggregate_codex(codex_threads, model_cache, custom);

    let filtered_claude = filtering::filter_claude(
        claude_result.claude_model_usage.clone(),
        claude_result.claude_model_tokens_daily.clone(),
        &{
            let mut keys = std::collections::HashSet::new();
            for entry in &claude_result.claude_model_tokens_daily {
                for key in entry.keys() {
                    if key != "date" {
                        keys.insert(key.clone());
                    }
                }
            }
            keys
        },
    );

    let filtered_codex = filtering::filter_codex(
        codex_result.codex_daily_by_model.clone(),
        codex_result.codex_by_model.clone(),
        &codex_result.all_codex_model_keys,
    );

    stats::compute_and_assemble(
        claude_result,
        filtered_claude,
        codex_result,
        filtered_codex,
        claude_stats.is_some() || claude_project_tokens.is_some(),
        codex_threads.is_some(),
        warnings,
        custom,
    )
}
