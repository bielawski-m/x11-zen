// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod background_listener;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![])
        .setup(|app| {
            let app_handle = app.handle().clone();
            std::thread::spawn(move || {
                background_listener::run(app_handle);
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error running tauri");
}
