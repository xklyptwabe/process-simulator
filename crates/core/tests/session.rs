use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

use process_simulator_core::{KnownGame, Simulator};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tempfile::TempDir;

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

fn is_running(image_name: &str, exe_path: &Path) -> bool {
    running_processes().iter().any(|(name, exe)| {
        name.eq_ignore_ascii_case(image_name) && exe.as_deref() == Some(exe_path)
    })
}

fn eventually(condition: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if condition() {
            return true;
        }
        sleep(Duration::from_millis(50));
    }
    condition()
}

const IMAGE_NAME: &str = "tracer-game.exe";

fn game() -> KnownGame {
    KnownGame::new("Tracer Game", IMAGE_NAME)
}

fn expected_stub_path(stub_root: &TempDir) -> PathBuf {
    stub_root.path().join("Tracer Game").join(IMAGE_NAME)
}

#[test]
fn starting_a_session_runs_a_stub_under_the_games_executable_name() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = Simulator::new(stub_root.path());

    simulator.start_session(&game()).unwrap();

    let expected = expected_stub_path(&stub_root);
    assert!(expected.is_file(), "Stub file placed at {expected:?}");
    assert!(
        eventually(|| is_running(IMAGE_NAME, &expected)),
        "a process named tracer-game.exe running from {expected:?} appears in the process list"
    );
}

#[test]
fn stopping_a_session_ends_the_process_and_removes_its_file() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = Simulator::new(stub_root.path());
    let expected = expected_stub_path(&stub_root);
    let id = simulator.start_session(&game()).unwrap();
    assert!(eventually(|| is_running(IMAGE_NAME, &expected)));

    simulator.stop_session(id).unwrap();

    assert!(
        eventually(|| !is_running(IMAGE_NAME, &expected)),
        "the process is gone from the process list"
    );
    assert!(!expected.exists(), "the Stub file is removed");
    assert!(
        simulator.sessions().is_empty(),
        "the Session is no longer active"
    );
}

#[test]
fn starting_a_session_never_overwrites_a_file_it_did_not_create() {
    let stub_root = TempDir::new().unwrap();
    let foreign = expected_stub_path(&stub_root);
    std::fs::create_dir_all(foreign.parent().unwrap()).unwrap();
    std::fs::write(&foreign, b"someone else's file").unwrap();
    let mut simulator = Simulator::new(stub_root.path());

    assert!(
        simulator.start_session(&game()).is_err(),
        "the Session is not started"
    );

    assert_eq!(std::fs::read(&foreign).unwrap(), b"someone else's file");
    assert!(simulator.sessions().is_empty());
    assert!(!is_running(IMAGE_NAME, &foreign));
}
