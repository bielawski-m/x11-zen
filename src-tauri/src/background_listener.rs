use std::sync::{Arc, Mutex};
use std::vec;
use std::{process::Command, thread, time::Duration};

use tauri::AppHandle;
// use x11_zen_lib::open_gui;

// structs
#[derive(Clone, Debug)]
pub struct UserApp {
    app_id: String,
}
impl UserApp {
    pub fn new(wmctrl_line: &str) -> Self {
        const ID_LENGTH: usize = 10;
        let app_id_reference = &wmctrl_line[0..ID_LENGTH];

        Self {
            app_id: app_id_reference.to_string(),
        }
    }

    pub fn map(&self) {
        let _ = Command::new("xdotool")
            .args(["windowmap", &self.app_id])
            .spawn()
            .expect("xdotool map error")
            .wait();
    }

    pub fn unmap(&self) {
        let _ = Command::new("xdotool")
            .args(["windowunmap", &self.app_id])
            .spawn()
            .expect("xdotool unmap error")
            .wait();
    }

    pub fn kill(&self) {
        let _ = Command::new("xkill")
            .args(["-id", &self.app_id])
            .spawn()
            .expect("error on window close")
            .wait();
    }
}

#[derive(Clone, Debug)]
pub struct BackgroundListener {
    opened_windows: Arc<Mutex<Vec<UserApp>>>,
}
impl BackgroundListener {
    pub fn new() -> Self {
        BackgroundListener {
            opened_windows: Arc::new(Mutex::new(vec![])),
        }
    }

    pub fn add_window_to_opened(&self, app: UserApp) {
        self.opened_windows.lock().unwrap().push(app);
    }

    pub fn is_window_opened(&self, app: &UserApp) -> bool {
        let is_opened = self
            .opened_windows
            .lock()
            .unwrap()
            .iter()
            .any(|x| x.app_id == app.app_id);
        is_opened
    }
}
// structs end

pub fn run(app_handle: AppHandle) {
    wait_for_windows(vec!["firefox"]);
}

fn wait_for_windows(window_names: Vec<&str>) {
    let listener = BackgroundListener::new();

    loop {
        let windows = get_windows_from_wmctrl();

        for wmctrl_line in String::from_utf8_lossy(&windows).lines() {
            for window_name in &window_names {
                if wmctrl_line.contains(window_name) {
                    let app: UserApp = UserApp::new(wmctrl_line);
                    if !listener.is_window_opened(&app) {
                        listener.add_window_to_opened(app.clone());
                        app_found(listener.clone(), app);
                    }
                }
            }
        }

        thread::sleep(Duration::from_millis(1000)); // recognises slower, eats reasonable amount of memory -> could use x11rb
    }
}

fn get_windows_from_wmctrl() -> Vec<u8> {
    let output = Command::new("wmctrl")
        .arg("-lx")
        .output()
        .expect("wmctrl failed");

    output.stdout
}

fn app_found(listener: BackgroundListener, user_app: UserApp) {
    //TODO: fandangle app_handle from main into here, using this you can launch a tauri webviewwindow which should finally allow me to launch the gui
    // -> from this, uuid then send back events so that they particularly affect this window? or just like have it return true if the user clicks a button and false if the user exits the app
    let _ = thread::spawn(move || {
        // app.unmap();
        dbg!(listener)
        // open_gui("pingas");

        // app.map()
    });
}
