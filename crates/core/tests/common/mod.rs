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

fn running_processes() -> Vec<(String, Option<PathBuf>)> {
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    system
        .processes()
        .values()
        .map(|p| {
            (
                p.name().to_string_lossy().into_owned(),
                p.exe().map(Path::to_path_buf),
            )
        })
        .collect()
}

pub fn is_running(image_name: &str, exe_path: &Path) -> bool {
    running_processes().iter().any(|(name, exe)| {
        name.eq_ignore_ascii_case(image_name) && exe.as_deref() == Some(exe_path)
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
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    for process in system.processes().values() {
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
        .iter()
        .filter(|(_, exe)| exe.as_deref() == Some(exe_path))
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
