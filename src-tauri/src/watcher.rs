use notify::RecursiveMode;
use notify_debouncer_mini::{new_debouncer, DebouncedEvent, DebouncedEventKind};
use std::path::Path;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

use crate::cache::DashboardCache;
use crate::commands::compute_fresh_dashboard;
use crate::pricing::CustomPricing;

const WATCH_DEBOUNCE: Duration = Duration::from_secs(2);

pub fn start_watcher(app: AppHandle) -> Result<(), String> {
    let (tx, rx) = std::sync::mpsc::channel();

    let mut debouncer = new_debouncer(WATCH_DEBOUNCE, tx)
        .map_err(|e| format!("Failed to create debouncer: {e}"))?;

    let home = dirs::home_dir().ok_or("Cannot find home directory")?;
    let watch_paths = vec![home.join(".claude"), home.join(".codex")];

    let mut watched_paths = 0usize;
    let mut watch_errors = Vec::new();
    for path in &watch_paths {
        if path.exists() {
            match debouncer.watcher().watch(path, RecursiveMode::Recursive) {
                Ok(()) => watched_paths += 1,
                Err(err) => watch_errors.push(format!("{} ({err})", path.display())),
            }
        }
    }

    if watched_paths == 0 && !watch_errors.is_empty() {
        return Err(format!(
            "Failed to register file watcher for any data directory: {}",
            watch_errors.join("; ")
        ));
    }

    if !watch_errors.is_empty() {
        eprintln!(
            "Some watcher paths could not be registered: {}",
            watch_errors.join("; ")
        );
    }

    std::thread::spawn(move || {
        let _debouncer = debouncer;

        loop {
            match rx.recv() {
                Ok(Ok(events)) => {
                    if !should_refresh(&events, &home) {
                        continue;
                    }

                    // Invalidate cache, recompute, and emit
                    let cache: &DashboardCache = app.state::<DashboardCache>().inner();
                    cache.invalidate();

                    let custom: &CustomPricing = app.state::<CustomPricing>().inner();
                    let data = compute_fresh_dashboard(custom);
                    let arc = cache.set(data);
                    let _ = app.emit("dashboard-updated", &*arc);
                }
                Ok(Err(err)) => eprintln!("Watcher error: {err:?}"),
                Err(_) => break,
            }
        }
    });

    Ok(())
}

fn should_refresh(events: &[DebouncedEvent], home: &Path) -> bool {
    events.iter().any(|event| {
        matches!(
            event.kind,
            DebouncedEventKind::Any | DebouncedEventKind::AnyContinuous
        ) && is_relevant_path(&event.path, home)
    })
}

fn is_relevant_path(path: &Path, home: &Path) -> bool {
    let claude_dir = home.join(".claude");
    let codex_dir = home.join(".codex");
    let claude_sessions = claude_dir.join(".sessions");
    let claude_projects = claude_dir.join("projects");
    let name = file_name(path);

    if name.eq_ignore_ascii_case("stats-cache.json") && path.starts_with(&claude_dir) {
        return true;
    }

    if path.starts_with(&claude_sessions) {
        return has_extension(path, "json");
    }

    if path.starts_with(&claude_projects) {
        return has_extension(path, "jsonl");
    }

    if path.starts_with(&codex_dir) {
        return is_relevant_codex_path(path);
    }

    false
}

fn is_relevant_codex_path(path: &Path) -> bool {
    let name = file_name(path);
    if name.starts_with("usage-dashboard.") {
        return false;
    }

    if has_extension(path, "jsonl") {
        return true;
    }

    name.starts_with("state_")
        && (name.ends_with(".sqlite")
            || name.ends_with(".sqlite-wal")
            || name.ends_with(".sqlite-shm")
            || name.ends_with(".sqlite-journal"))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_string()
}

fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .map(|value| value.eq_ignore_ascii_case(extension))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn claude_paths_are_filtered_correctly() {
        let home = PathBuf::from("/home/tester");
        assert!(is_relevant_path(
            &home.join(".claude").join("stats-cache.json"),
            &home
        ));
        assert!(is_relevant_path(
            &home.join(".claude").join(".sessions").join("a.json"),
            &home
        ));
        assert!(!is_relevant_path(
            &home.join(".claude").join(".sessions").join("a.tmp"),
            &home
        ));
        assert!(is_relevant_path(
            &home.join(".claude").join("projects").join("a.jsonl"),
            &home
        ));
    }

    #[test]
    fn codex_paths_ignore_internal_cache_files() {
        let home = PathBuf::from("/home/tester");
        assert!(is_relevant_path(
            &home.join(".codex").join("state_5.sqlite-wal"),
            &home
        ));
        assert!(is_relevant_path(
            &home.join(".codex").join("sessions").join("rollout.jsonl"),
            &home
        ));
        assert!(!is_relevant_path(
            &home
                .join(".codex")
                .join("usage-dashboard.codex-model-cache.json"),
            &home
        ));
    }
}
