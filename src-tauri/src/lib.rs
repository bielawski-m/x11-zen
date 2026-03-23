// // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
// #[tauri::command]
// fn greet(name: &str) -> String {
//     format!("Hello, {}! You've been greeted from Rust!", name)
// }

// pub fn open_gui(app: tauri::AppHandle, name: &str) {}

// if window killed and user hasn't pressed button then kill app

// pub fn create_window(app: tauri::AppHandle, name: &str) {
//     tauri::Builder::default()
//         .invoke_handler(tauri::generate_handler![greet])
//         .setup(|app| {
//             let handle = app.handle().clone();

//             std::thread::spawn(move || {
//                 // wait_for_window("thunderbird");
//                 create_window(handle, "1");
//             });

//             Ok(())
//         })
//         .run(tauri::generate_context!())
//         .expect("error running tauri")

//     tauri::WebviewWindowBuilder::new(&app, name, tauri::WebviewUrl::App("index.html".into()))
//         .title(name)
//         .build()
//         .unwrap();
// }

// below is the old code for how i used to work opening windows -> useful!

// fn main() {
//     tauri::Builder::default()
//         .setup(|app| {
//             let handle = app.handle().clone();

//             std::thread::spawn(move || {
//                 wait_for_window("thunderbird");
//                 create_window(handle);
//             });

//             Ok(())
//         })
//         .run(tauri::generate_context!())
//         .expect("error running tauri")
// }

// #[tauri::command]
// fn create_window(app: tauri::AppHandle) {
//     tauri::WebviewWindowBuilder::new(&app, "label", tauri::WebviewUrl::App("index.html".into()))
//         .build()
//         .unwrap();
// }
