use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
    Manager, WindowEvent, Wry,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

struct TrayState {
    open_item: MenuItem<Wry>,
    autostart_item: CheckMenuItem<Wry>,
    quit_item: MenuItem<Wry>,
    tray: TrayIcon<Wry>,
}

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

#[tauri::command]
fn set_tray_labels(
    app: tauri::AppHandle,
    state: tauri::State<'_, TrayState>,
    app_title: String,
    open: String,
    autostart: String,
    quit: String,
) {
    let _ = state.open_item.set_text(open);
    let _ = state.autostart_item.set_text(autostart);
    let _ = state.quit_item.set_text(quit);
    let _ = state.tray.set_tooltip(Some(&app_title));
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_title(&app_title);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .invoke_handler(tauri::generate_handler![set_tray_labels])
        .setup(|app| {
            let autolaunch = app.autolaunch();
            if !autolaunch.is_enabled().unwrap_or(false) {
                let _ = autolaunch.enable();
            }
            let is_auto = autolaunch.is_enabled().unwrap_or(true);
            let open_item = MenuItem::with_id(app, "open", "Open Daftari", true, None::<&str>)?;
            let autostart_item = CheckMenuItem::with_id(app, "autostart", "Run at Windows startup", true, is_auto, None::<&str>)?;
            let sep = PredefinedMenuItem::separator(app)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_item, &autostart_item, &sep, &quit_item])?;
            let autostart_for_cb = autostart_item.clone();
            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Daftari")
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "open" => show_main_window(app),
                    "autostart" => {
                        let al = app.autolaunch();
                        if al.is_enabled().unwrap_or(false) {
                            let _ = al.disable();
                            let _ = autostart_for_cb.set_checked(false);
                        } else {
                            let _ = al.enable();
                            let _ = autostart_for_cb.set_checked(true);
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        show_main_window(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let tray = tray_builder.build(app)?;
            app.manage(TrayState { open_item, autostart_item, quit_item, tray });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}