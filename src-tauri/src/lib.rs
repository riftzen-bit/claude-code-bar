pub mod auth;
pub mod claude_paths;
pub mod commands;
pub mod costs;
pub mod live;
pub mod model;
pub mod plan;
pub mod settings_bridge;
pub mod statusline;
pub mod transcripts;
pub mod usage_api;
pub mod windows;

use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::get_dashboard,
            commands::get_bridge_status,
            commands::get_usage,
            commands::get_auth_status,
            commands::save_auth_token,
            commands::enable_bridge,
            commands::disable_bridge,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
