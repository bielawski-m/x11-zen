use std::sync::{Arc, Mutex};
use std::vec;
use std::{process::Command, thread, time::Duration};
// use x11_zen_lib::open_gui;

// rather than having an 'is_mapped' variable, i could simply use the opened_windows app vector since once a window is sent there its kind of under management from its own thread
// -> might just keep it anyways as having the panic!() on map/unmap is helpful in debug

// so basically just loop over and then every time you can do a check if the window is opened and, if it is then ignore it otherwise call a thread that will lock it again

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

    pub fn map(mut self) {
        if self.is_mapped == true {
            panic!("tried to map a mapped window")
        }

        let _ = Command::new("xdotool")
            .args(["map", &self.app_id])
            .spawn()
            .expect("xdotool map error");
        self.is_mapped = true;
    }

    pub fn unmap(mut self) {
        if self.is_mapped == false {
            panic!("tried to unmap an unmapped window")
        }

        let _ = Command::new("xdotool")
            .args(["unmap", &self.app_id])
            .spawn()
            .expect("xdotool unmap error");
        self.is_mapped = false
    }

    pub fn kill(&self) {
        let _ = Command::new("xkill")
            .args(["-id", &self.app_id])
            .spawn()
            .expect("error on window close");
    }
}

pub struct BackgroundListener {
    opened_windows: Arc<Mutex<Vec<App>>>,
}
impl BackgroundListener {
    pub fn new() -> Self {
        BackgroundListener {
            opened_windows: Arc::new(Mutex::new(vec![])),
        }
    }

    pub fn add_window_to_opened(self, app: App) {
        self.opened_windows.lock().unwrap().push(app);
    }

    pub fn is_window_opened(&self, app: App) -> bool {
        let is_opened = self
            .opened_windows
            .lock()
            .unwrap()
            .iter()
            .any(|x| x.app_id == app.app_id);
        is_opened
    }
}

pub fn run() {
    wait_for_windows(vec!["firefox"]);
}

fn wait_for_windows(window_names: Vec<&str>) {
    // issue -> once im done waiting out the 5min and i proceed to turn the app off then i need to take the app out of detected_windows
    // -> unless other functions have access to these local variables (they dont) this seems impossible
    let listener = BackgroundListener {
        opened_windows: Arc::new(Mutex::new(vec![])),
    };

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
