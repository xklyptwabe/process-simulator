#![windows_subsystem = "windows"]

fn main() {
    loop {
        std::thread::park();
    }
}
