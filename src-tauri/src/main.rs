#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(debug_assertions)]
mod capture;
mod core;
mod icon;
mod panel;
mod picker;
mod remember;
mod shell;
mod store;
mod win;

fn main() {
    use tauri::Manager;
    let builder = tauri::Builder::default()
        .manage(picker::Picker::default())
        .manage(panel::Panels::default())
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            shell::show(app)
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build());
    #[cfg(not(feature = "store"))]
    let builder = builder.plugin(
        tauri_plugin_autostart::Builder::new()
            .app_name("PinGleam")
            .build(),
    );
    builder
        .invoke_handler(tauri::generate_handler![
            panel::fit_panel,
            panel::set_material,
            shell::list_pinned,
            shell::list_remembered,
            shell::set_opacity,
            shell::toggle_click_through,
            shell::set_off_record,
            shell::touch_source,
            shell::set_remember,
            shell::forget_app,
            shell::unpin,
            shell::unpin_all,
            shell::pin_foreground,
            shell::set_peek,
            shell::product_name,
            shell::shortcuts::get_hotkeys,
            shell::shortcuts::set_hotkey,
            shell::shortcuts::reset_hotkeys,
            shell::shortcuts::pause_hotkeys,
            shell::shortcuts::resume_hotkeys,
            #[cfg(not(feature = "store"))]
            shell::updates::card::update_action,
            shell::hide_flyout,
            shell::open_support,
            shell::open_main,
            picker::start_picker,
            picker::finish_picker,
            picker::picker_key
        ])
        .setup(|app| {
            if let Err(e) = shell::setup(app.handle()) {
                shell::report_fatal(app.handle(), &e);
                app.handle().exit(1);
            }
            Ok(())
        })
        .on_window_event(|w, event| {
            if w.label() == "main"
                && matches!(
                    event,
                    tauri::WindowEvent::Focused(false)
                        | tauri::WindowEvent::CloseRequested { .. }
                        | tauri::WindowEvent::Destroyed
                )
            {
                shell::shortcuts::cancel_recorder(w.app_handle());
            }
            if w.label() == "main"
                && matches!(
                    event,
                    tauri::WindowEvent::Moved(_) | tauri::WindowEvent::ScaleFactorChanged { .. }
                )
            {
                let _ = panel::fit_board(w);
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if w.label().starts_with("picker-") {
                    picker::cancel(w.app_handle());
                }
                #[cfg(not(feature = "store"))]
                if w.label() == "update" {
                    shell::updates::card::action(w.app_handle(), false);
                    return;
                }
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
