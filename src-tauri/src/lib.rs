pub mod aggregator;
pub mod cache;
pub mod claude_reader;
pub mod codex_reader;
pub mod commands;
pub mod pricing;
pub mod types;
pub mod watcher;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(cache::DashboardCache::new())
        .manage(pricing::CustomPricing::new())
        .invoke_handler(tauri::generate_handler![
            commands::get_dashboard_data,
            commands::get_all_pricing,
            commands::set_custom_pricing,
            commands::reset_pricing,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            if let Err(e) = watcher::start_watcher(handle) {
                eprintln!("Failed to start file watcher: {}", e);
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
