use std::collections::{HashMap, HashSet};

use crate::pricing::codex_model_key;
use crate::types::{CodexModelEntry, ModelUsage};
use super::helpers::daily_key_has_tokens;

pub(super) struct FilteredClaude {
    pub claude_model_usage: HashMap<String, ModelUsage>,
    pub claude_model_tokens_daily: Vec<HashMap<String, serde_json::Value>>,
    pub clean_claude_keys: HashSet<String>,
}

pub(super) struct FilteredCodex {
    pub codex_daily_by_model: Vec<HashMap<String, serde_json::Value>>,
    pub codex_by_model: Vec<CodexModelEntry>,
    pub clean_codex_keys: HashSet<String>,
}

pub(super) fn filter_claude(
    claude_model_usage: HashMap<String, ModelUsage>,
    claude_model_tokens_daily: Vec<HashMap<String, serde_json::Value>>,
    all_claude_model_keys: &HashSet<String>,
) -> FilteredClaude {
    // Collect all model keys from daily entries
    let mut all_keys = all_claude_model_keys.clone();
    for entry in &claude_model_tokens_daily {
        for key in entry.keys() {
            if key != "date" {
                all_keys.insert(key.clone());
            }
        }
    }

    // Filter junk from model usage
    let mut claude_model_usage_clean = claude_model_usage;
    let junk_names: Vec<String> = claude_model_usage_clean
        .keys()
        .filter(|name| {
            let lower = name.to_lowercase();
            if lower.contains("synthetic") {
                return true;
            }
            if let Some(m) = claude_model_usage_clean.get(*name) {
                if lower == "unknown"
                    && (m.input + m.output + m.cache_read + m.cache_create) == 0
                {
                    return true;
                }
            } else {
                return true;
            }
            false
        })
        .cloned()
        .collect();
    for name in &junk_names {
        claude_model_usage_clean.remove(name);
    }

    let clean_claude_keys: HashSet<String> = all_keys
        .iter()
        .filter(|k| {
            let lower = k.to_lowercase();
            !lower.contains("synthetic")
                && (lower != "unknown"
                    || daily_key_has_tokens(&claude_model_tokens_daily, k))
        })
        .cloned()
        .collect();

    // Clean daily entries
    let claude_model_tokens_daily: Vec<HashMap<String, serde_json::Value>> =
        claude_model_tokens_daily
            .into_iter()
            .map(|mut entry| {
                let keys_to_remove: Vec<String> = entry
                    .keys()
                    .filter(|k| *k != "date" && !clean_claude_keys.contains(*k))
                    .cloned()
                    .collect();
                for k in keys_to_remove {
                    entry.remove(&k);
                }
                entry
            })
            .collect();

    FilteredClaude {
        claude_model_usage: claude_model_usage_clean,
        claude_model_tokens_daily,
        clean_claude_keys,
    }
}

pub(super) fn filter_codex(
    codex_daily_by_model: Vec<HashMap<String, serde_json::Value>>,
    codex_by_model: Vec<CodexModelEntry>,
    all_codex_model_keys: &HashSet<String>,
) -> FilteredCodex {
    let clean_codex_keys: HashSet<String> = all_codex_model_keys
        .iter()
        .filter(|k| *k != "unknown" || daily_key_has_tokens(&codex_daily_by_model, k))
        .cloned()
        .collect();

    // Clean daily entries
    let codex_daily_by_model: Vec<HashMap<String, serde_json::Value>> = codex_daily_by_model
        .into_iter()
        .map(|mut entry| {
            let keys_to_remove: Vec<String> = entry
                .keys()
                .filter(|k| *k != "date" && !clean_codex_keys.contains(*k))
                .cloned()
                .collect();
            for k in keys_to_remove {
                entry.remove(&k);
            }
            entry
        })
        .collect();

    // Filter codex_by_model to remove zero-token unknown
    let codex_by_model: Vec<CodexModelEntry> = codex_by_model
        .into_iter()
        .filter(|item| {
            let key = codex_model_key(&item.model);
            key != "unknown" || item.tokens > 0
        })
        .collect();

    FilteredCodex {
        codex_daily_by_model,
        codex_by_model,
        clean_codex_keys,
    }
}
