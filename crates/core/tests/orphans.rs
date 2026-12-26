mod common;

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use common::{eventually, is_running, kill_processes_running};
use process_simulator_core::KnownGame;
use tempfile::TempDir;

const HOST_STUB_ROOT: &str = "PROCESS_SIMULATOR_TEST_HOST_STUB_ROOT";
const IMAGE_NAME: &str = "orphan-game.exe";
const STARTED_MARKER: &str = "host-started";

// Not a real test: the host process that the test below spawns and kills.
#[test]
fn host_process() {
    let Some(stub_root) = std::env::var_os(HOST_STUB_ROOT) else {
        return;
    };
    let marker = Path::new(&stub_root).join(STARTED_MARKER);
    let mut simulator = common::simulator(stub_root);
    simulator
        .start_session(&KnownGame::new("Orphan Game", IMAGE_NAME))
        .unwrap();
    std::fs::write(marker, b"").unwrap();
    sleep(Duration::from_secs(60));
}

fn spawn_host(stub_root: &Path) -> Child {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "host_process"])
        .env(HOST_STUB_ROOT, stub_root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

#[test]
fn killing_the_host_process_abruptly_terminates_its_stubs() {
    let stub_root = TempDir::new().unwrap();
    let stub: PathBuf = stub_root.path().join("Orphan Game").join(IMAGE_NAME);
    let mut host = spawn_host(stub_root.path());
    let marker = stub_root.path().join(STARTED_MARKER);
    let started = eventually(|| marker.exists() && is_running(IMAGE_NAME, &stub));

    host.kill().unwrap();
    host.wait().unwrap();

    let terminated = eventually(|| !is_running(IMAGE_NAME, &stub));
    if !terminated {
        kill_processes_running(&stub);
    }
    assert!(started, "the host started its Stub");
    assert!(terminated, "the Stub outlived its host");

    let mut restarted = common::simulator(stub_root.path());
    restarted.clean_up_leftovers().unwrap();
    assert!(!stub.exists());
    restarted
        .start_session(&KnownGame::new("Orphan Game", IMAGE_NAME))
        .unwrap();
    assert!(eventually(|| is_running(IMAGE_NAME, &stub)));
}
