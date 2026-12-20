pub mod commands;
pub mod error;
pub mod game_library;
pub mod heroic;
pub mod gamepad;
pub mod input_config;
pub mod launcher;
pub mod loader;
pub mod neutron_dl;
pub mod paths;
pub mod runtime;
pub mod runtime_bridge;
pub mod settings;
pub mod steam_import;
pub mod coverart;
pub mod vdf;

use commands::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // One-time rebrand migration: move legacy ~/.local/share/looni, ~/.looni,
    // and ~/Games/looni to their mythix equivalents before anything reads them.
    paths::migrate_legacy_data();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_games, add_game, remove_game, update_game_config, update_game_meta, set_game_collections,
            get_compat_tools,
            get_runtime_status, install_runtime_cmd, check_runtime_update, neutron_diag,
            list_neutron_builds, install_neutron_build, neutron_install_dir,
            launch_game, kill_game, dry_run_launch,
            setup_prefix,
            scan_steam, import_steam_game, import_custom_game, find_exe,
            scan_heroic, import_heroic_game,
            preview_loader_import, import_loader_game,
            locate_saves, open_saves_folder,
            fetch_cover, import_cover, clear_cover,
            get_settings, save_settings,
            window_minimize, window_maximize, window_close, window_hide, window_show,
            get_controller_type, get_controller_status,
            check_hidraw_access, install_udev_rules,
        ])
        .on_window_event(|window, event| {
            // Controller nav pauses while another window (usually the game)
            // has focus, so in-game presses can't click launcher buttons.
            if let tauri::WindowEvent::Focused(focused) = event {
                use tauri::Manager;
                if window.label() == "main" {
                    gamepad::set_window_focused(window.app_handle(), *focused);
                }
            }
        })
        .setup(|app| {
            gamepad::start_monitor(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running mythix launcher");
}
