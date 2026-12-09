mod commands;
mod hotkey;
mod system_brightness;
mod system_volume;
mod system_window_actions;
mod tray;
mod window_manager;

use std::sync::atomic::AtomicBool;
use tauri::Manager;
use tauri_plugin_global_shortcut::GlobalShortcutExt;

pub struct AppState {
    pub hotkey_enabled: AtomicBool,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        if let Err(error) = tray::show_main_window(app) {
            eprintln!("Could not restore existing GestureOS instance: {error}");
        }
    }));
    builder
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState {
            hotkey_enabled: AtomicBool::new(true),
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_open_windows,
            commands::activate_window,
            commands::hide_window,
            commands::show_window,
            commands::set_hotkey_enabled,
            commands::get_hotkey_enabled,
            commands::get_system_volume,
            commands::set_system_volume,
            commands::get_system_brightness,
            commands::set_system_brightness,
            commands::start_alt_tab,
            commands::step_alt_tab,
            commands::stop_alt_tab
        ])
        .setup(|app| {
            tray::install(app.handle())?;
            if let Err(error) = hotkey::register(app.handle()) {
                app.state::<AppState>()
                    .hotkey_enabled
                    .store(false, std::sync::atomic::Ordering::SeqCst);
                eprintln!("GestureOS hotkey could not be registered: {error}");
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" { return; }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let app = window.app_handle().clone();
                let handle = app.clone();
                // Defer native window changes until after the close event.
                if let Err(error) = app.run_on_main_thread(move || {
                    if let Err(error) = tray::hide_main_window(&handle) {
                        eprintln!("Could not hide GestureOS window: {error}");
                    }
                }) {
                    eprintln!("Could not schedule hiding GestureOS: {error}");
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building GestureOS")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                if let Err(error) = system_window_actions::stop_alt_tab() {
                    eprintln!("Could not release Alt+Tab modifier: {error}");
                }
                if let Err(error) = app.global_shortcut().unregister_all() {
                    eprintln!("Could not release GestureOS global shortcuts: {error}");
                }
            }
        })
}
