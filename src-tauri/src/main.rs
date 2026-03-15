// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{process::Command, thread, time::Duration};

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();

            std::thread::spawn(move || {
                wait_for_window("thunderbird");
                create_window(handle);
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error running tauri")
}

#[tauri::command]
fn create_window(app: tauri::AppHandle) {
    tauri::WebviewWindowBuilder::new(&app, "label", tauri::WebviewUrl::App("index.html".into()))
        .build()
        .unwrap();
}

fn wait_for_window(window_name: &str) {
    // TODO: convert to use x11rb to listen for when window launches so i dont have to eat memory like pacman
    'outerloop: loop {
        let windows = get_windows_from_wmctrl();

        for line in String::from_utf8_lossy(&windows).lines() {
            if line.to_lowercase().contains(window_name) {
                thread::sleep(Duration::from_millis(500));
                break 'outerloop;
            }
        }

        thread::sleep(Duration::from_millis(1000)); // recognises slower, eats reasonable amount of memory
    }
}

fn get_windows_from_wmctrl() -> Vec<u8> {
    let output = Command::new("wmctrl")
        .arg("-lx")
        .output()
        .expect("wmctrl failed");

    output.stdout
}
