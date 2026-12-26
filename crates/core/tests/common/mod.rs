#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

use process_simulator_core::{SettingsStore, Simulator};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

pub fn simulator(stub_root: impl AsRef<Path>) -> Simulator {
    let stub_root = stub_root.as_ref();
    let settings_file = stub_root.join("unsaved-settings.json");
    Simulator::new(SettingsStore::new(settings_file, stub_root))
}

fn running_processes() -> System {
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    system
}

pub fn is_running(image_name: &str, exe_path: &Path) -> bool {
    running_processes().processes().values().any(|process| {
        process
            .name()
            .to_string_lossy()
            .eq_ignore_ascii_case(image_name)
            && process.exe() == Some(exe_path)
    })
}

pub fn has_minimised_window(exe_path: &Path) -> bool {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    };

    struct Search {
        pid: u32,
        found: bool,
    }

    unsafe extern "system" fn check_window(window: HWND, data: LPARAM) -> i32 {
        // SAFETY: EnumWindows calls us synchronously with the borrowed search state.
        let search = &mut *(data as *mut Search);
        let mut owner = 0;
        GetWindowThreadProcessId(window, &mut owner);
        search.found = owner == search.pid && IsWindowVisible(window) != 0 && IsIconic(window) != 0;
        i32::from(!search.found)
    }

    running_processes()
        .processes()
        .iter()
        .any(|(pid, process)| {
            if process.exe() != Some(exe_path) {
                return false;
            }
            let mut search = Search {
                pid: pid.as_u32(),
                found: false,
            };
            // SAFETY: search stays live throughout enumeration.
            unsafe {
                EnumWindows(
                    Some(check_window),
                    std::ptr::from_mut(&mut search) as LPARAM,
                )
            };
            search.found
        })
}

pub fn eventually(condition: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if condition() {
            return true;
        }
        sleep(Duration::from_millis(50));
    }
    condition()
}

pub fn kill_processes_running(exe_path: &Path) {
    for process in running_processes().processes().values() {
        if process.exe() == Some(exe_path) {
            process.kill();
        }
    }
    assert!(eventually(|| !is_running(
        &exe_path.file_name().unwrap().to_string_lossy(),
        exe_path
    )));
}

pub fn count_running(exe_path: &Path) -> usize {
    running_processes()
        .processes()
        .values()
        .filter(|process| process.exe() == Some(exe_path))
        .count()
}

pub struct ReadOnlyFolder(PathBuf);

impl ReadOnlyFolder {
    pub fn new(path: PathBuf, denied: &str) -> Self {
        std::fs::create_dir_all(&path).unwrap();
        icacls(&path, &["/deny", &format!("*S-1-1-0:({denied})")]);
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for ReadOnlyFolder {
    fn drop(&mut self) {
        icacls(&self.0, &["/remove:d", "*S-1-1-0"]);
    }
}

fn icacls(path: &Path, arguments: &[&str]) {
    let output = std::process::Command::new("icacls")
        .arg(path)
        .args(arguments)
        .output()
        .unwrap();
    assert!(output.status.success(), "icacls failed: {output:?}");
}
