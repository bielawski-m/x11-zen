use std::{process::Command, thread, time::Duration};
// use x11_zen_lib::open_gui;

struct App {
    app_id: String,
    is_mapped: bool,
}

impl App {
    pub fn new(wmctrl_line: &str) -> Self {
        const ID_LENGTH: usize = 10;
        let app_id_reference = &wmctrl_line[0..ID_LENGTH];

        Self {
            app_id: app_id_reference.to_string(),
            is_mapped: true,
        }
    }

    pub fn map(&self) {
        let _ = Command::new("xdotool")
            .args(["map", &self.app_id])
            .spawn()
            .expect("xdotool map error");
    }

    pub fn unmap(&self) {
        let _ = Command::new("xdotool")
            .args(["unmap", &self.app_id])
            .spawn()
            .expect("xdotool unmap error");
    }

    pub fn kill(&self) {
        let _ = Command::new("xkill")
            .args(["-id", &self.app_id])
            .spawn()
            .expect("error on window close");
    }
}

pub fn run() {
    assert!("banana".contains("nana"));

    wait_for_windows(vec!["firefox"]);
}

fn wait_for_windows(window_names: Vec<&str>) {
    // issue -> once im done waiting out the 5min and i proceed to turn the app off then i need to take the app out of detected_windows
    // -> unless other functions have access to these local variables (they dont) this seems impossible
    let mut detected_windows: Vec<&str> = Vec::new();

    loop {
        let windows = get_windows_from_wmctrl();

        'outer: for wmctrl_line in String::from_utf8_lossy(&windows).lines() {
            for window_name in &window_names {
                if wmctrl_line.contains(window_name) && !detected_windows.contains(window_name) {
                    detected_windows.push(window_name);
                    found_app(App::new(wmctrl_line));

                    continue 'outer;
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

fn found_app(app: App) {
    return;
}

// example for working with threads !!!1
// let h1 = thread::spawn(move || loop {
//     println!("fuck");
//     thread::sleep(Duration::from_millis(500));
// });

// let h2 = thread::spawn(move || loop {
//     println!("bitch");
//     thread::sleep(Duration::from_millis(500));
// });

// h1.join().unwrap();
// h2.join().unwrap();
