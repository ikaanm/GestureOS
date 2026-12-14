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

/// Passed by the Alt+Copilot helper to make a running instance quit completely.
pub const EXIT_ARGUMENT: &str = "--exit";
/// Passed by the Alt+Copilot helper to start in the tray without showing the window.
pub const TRAY_ARGUMENT: &str = "--tray";

pub struct AppState {
    pub hotkey_enabled: AtomicBool,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
        if args.iter().any(|arg| arg == EXIT_ARGUMENT) {
            app.exit(0);
        } else if let Err(error) = tray::show_main_window(app) {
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
            // Nothing was running to close: quit before creating the tray or showing a window.
            if std::env::args().skip(1).any(|arg| arg == EXIT_ARGUMENT) {
                app.handle().exit(0);
                return Ok(());
            }
            tray::install(app.handle())?;
            if let Err(error) = hotkey::register(app.handle()) {
                app.state::<AppState>()
                    .hotkey_enabled
                    .store(false, std::sync::atomic::Ordering::SeqCst);
                eprintln!("GestureOS hotkey could not be registered: {error}");
            }
            // The main window is created hidden. WebView2 creation pumps a nested message
            // loop, and a close request that arrives before Tauri registers the window
            // bypasses CloseRequested and quits the app. Show it only once the window,
            // its close handler and the tray icon all exist.
            let start_in_tray = std::env::args().skip(1).any(|arg| arg == TRAY_ARGUMENT);
            if !start_in_tray {
                if let Err(error) = tray::show_main_window(app.handle()) {
                    eprintln!("Could not show GestureOS on startup: {error}");
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" { return; }
            let hide = match event {
                tauri::WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    true
                }
                // Minimizing goes to the tray as well, instead of the taskbar.
                tauri::WindowEvent::Resized(_) => window.is_minimized().unwrap_or(false),
                _ => false,
            };
            if hide {
                if let Err(error) = tray::schedule_hide(window.app_handle()) {
                    eprintln!("{error}");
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
