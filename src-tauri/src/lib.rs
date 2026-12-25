pub mod commands;
pub mod launcher;
pub mod models;

use commands::{
    add_game, delete_prefix, get_library, get_os_theme, get_system_info, load_library_sync,
    open_folder, remove_game, resolve_library_path, save_cover_image, scan_exe_files,
    scan_proton_versions, update_game, update_settings,
};
use launcher::{
    check_dependencies, get_game_logs, get_running_games, launch_game, run_winetricks, stop_game,
};
use models::AppState;
use std::collections::HashMap;
use tokio::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let library_path = resolve_library_path();
    let initial_library = load_library_sync(&library_path);

    let state = AppState {
        library: Mutex::new(initial_library),
        library_path,
        running_processes: Mutex::new(HashMap::new()),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_library,
            update_settings,
            add_game,
            update_game,
            remove_game,
            scan_proton_versions,
            scan_exe_files,
            save_cover_image,
            get_system_info,
            launch_game,
            stop_game,
            get_running_games,
            get_game_logs,
            open_folder,
            delete_prefix,
            run_winetricks,
            check_dependencies,
            get_os_theme,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
