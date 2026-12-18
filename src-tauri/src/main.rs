#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod icon;
mod shell;
mod store;
mod win;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            shell::show(app)
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            shell::list_pinned,
            shell::set_opacity,
            shell::toggle_click_through,
            shell::unpin,
            shell::unpin_all,
            shell::pin_foreground,
            shell::product_name
        ])
        .setup(|app| {
            if let Err(e) = shell::setup(app.handle()) {
                shell::report_fatal(app.handle(), &e);
                app.handle().exit(1);
            }
            Ok(())
        })
        .on_window_event(|w, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = w.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("Cannot start desktop app")
        .run(|app, event| {
            if matches!(
                event,
                tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit
            ) {
                shell::exit(app)
            }
        });
}
