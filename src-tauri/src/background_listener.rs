use std::{process::Command, thread, time::Duration};
// use x11_zen_lib::create_window;

pub fn run() {
    wait_for_window("firefox");
}

//TODO: vector of object which has internal string boolean where its window id then whether its blocked or not
// -> this is changed synchronously then after you go into an async thread for launching the gui for app block

// TODO: convert to use x11rb to listen for when window launches so i dont have to eat memory like pacman
fn wait_for_window(window_name: &str) {
    'outerloop: loop {
        let windows = get_windows_from_wmctrl();

        for line in String::from_utf8_lossy(&windows).lines() {
            if line.to_lowercase().contains(window_name) {
                thread::sleep(Duration::from_millis(500));
                break 'outerloop;
            }
        }

        thread::sleep(Duration::from_millis(1000)); // recognises slower, eats reasonable amount of memory

        // TODO: create a window
        // prior to doing this, unmap firefox window -> if it contains windowname then assign the first 10 to a string
        // focus on this after having the mapping/gui set up
    }
}

fn create_window(window_id: &str) {
    // unmap original window
}

fn get_window_id(line: &str) -> &str {
    const ID_LENGTH: usize = 10;

    return &line[0..ID_LENGTH];
}

// --> method for having it work for several windows
// fn wait_for_windows(window_names: Vec<&str>) {
//     'outerloop: loop {
//         let windows = get_windows_from_wmctrl();

//         for line in String::from_utf8_lossy(&windows).lines() {
//             for name in window_names {
//                 if line.contains(name) {
//                     //TODO: logic for synchronously leaving this n whatnot
//                 }
//             }
//         }
//     }
// }

fn get_windows_from_wmctrl() -> Vec<u8> {
    let output = Command::new("wmctrl")
        .arg("-lx")
        .output()
        .expect("wmctrl failed");

    output.stdout
}
