use std::collections::HashMap;

use crate::types::{ClaudeProjectTokens, ClaudeStats, DailyActivity, ModelUsage};
use super::helpers::{merge_daily, merge_model_usage};

pub(super) struct ClaudeAggResult {
    pub claude_daily: Vec<DailyActivity>,
    pub claude_model_tokens_daily: Vec<HashMap<String, serde_json::Value>>,
    pub claude_model_usage: HashMap<String, ModelUsage>,
    pub claude_hour_counts: HashMap<String, u64>,
}

pub(super) fn aggregate_claude(
    claude_stats: Option<&ClaudeStats>,
    claude_project_tokens: Option<&ClaudeProjectTokens>,
    recent_sessions: &[DailyActivity],
) -> ClaudeAggResult {
    // --- Daily activity merge ---
    let mut claude_daily: Vec<DailyActivity> = Vec::new();
    if let Some(stats) = claude_stats {
        claude_daily = stats.daily_activity.clone();
    }
    if !recent_sessions.is_empty() {
        let mut daily_index: HashMap<String, usize> = claude_daily
            .iter()
            .enumerate()
            .map(|(idx, day)| (day.date.clone(), idx))
            .collect();
        for rs in recent_sessions {
            if let Some(&idx) = daily_index.get(&rs.date) {
                claude_daily[idx].sess += rs.sess;
            } else {
                daily_index.insert(rs.date.clone(), claude_daily.len());
                claude_daily.push(rs.clone());
            }
        }
        claude_daily.sort_by(|a, b| a.date.cmp(&b.date));
    }

    // --- Daily tokens: merge JSONL + stats-cache ---
    let claude_model_tokens_daily = merge_daily(
        claude_project_tokens
            .map(|pt| pt.daily_model_tokens.as_slice())
            .unwrap_or(&[]),
        claude_stats
            .map(|s| s.daily_model_tokens.as_slice())
            .unwrap_or(&[]),
    );

    // --- Model usage: merge JSONL + stats-cache ---
    let claude_model_usage = merge_model_usage(
        claude_project_tokens.map(|pt| &pt.model_usage),
        claude_stats.map(|s| &s.model_usage),
    );

    let claude_hour_counts: HashMap<String, u64> = claude_stats
        .map(|s| s.hour_counts.clone())
        .unwrap_or_default();

    ClaudeAggResult {
        claude_daily,
        claude_model_tokens_daily,
        claude_model_usage,
        claude_hour_counts,
    }
}
