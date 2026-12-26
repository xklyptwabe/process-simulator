mod common;

use std::path::PathBuf;
use std::thread::sleep;
use std::time::Duration;

use common::{count_running, eventually, is_running, kill_processes_running};
use process_simulator_core::{Catalog, KnownGame};
use tempfile::TempDir;

const IMAGE_NAME: &str = "tracer-game.exe";

fn game() -> KnownGame {
    KnownGame::new("Tracer Game", IMAGE_NAME)
}

fn expected_stub_path(stub_root: &TempDir) -> PathBuf {
    stub_root.path().join("Tracer Game").join(IMAGE_NAME)
}

const OTHER_IMAGE_NAME: &str = "other-game.exe";

fn other_game() -> KnownGame {
    KnownGame::new("Other Game", OTHER_IMAGE_NAME)
}

fn other_stub_path(stub_root: &TempDir) -> PathBuf {
    stub_root.path().join("Other Game").join(OTHER_IMAGE_NAME)
}

#[test]
fn starting_a_session_runs_a_stub_under_the_games_executable_name() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = common::simulator(stub_root.path());

    simulator.start_session(&game()).unwrap();

    let expected = expected_stub_path(&stub_root);
    assert!(expected.is_file(), "Stub file placed at {expected:?}");
    assert!(
        eventually(|| is_running(IMAGE_NAME, &expected)),
        "a process named tracer-game.exe running from {expected:?} appears in the process list"
    );
}

#[test]
fn a_session_starts_a_minimised_stub_at_the_catalog_relative_path() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = common::simulator(stub_root.path());
    let catalog = Catalog::from_json(include_str!("fixtures/detectable.json")).unwrap();
    let game = catalog.search("Gamma Ray")[0];

    simulator.start_session(game).unwrap();

    let expected = stub_root.path().join("Gamma Ray/bin/gammaray.exe");
    assert!(
        eventually(|| common::has_minimised_window(&expected)),
        "the Stub at {expected:?} owns a visible, minimised top-level window"
    );
}

#[test]
fn stopping_a_session_ends_the_process_and_removes_its_file() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = common::simulator(stub_root.path());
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
    let mut simulator = common::simulator(stub_root.path());

    assert!(
        simulator.start_session(&game()).is_err(),
        "the Session is not started"
    );

    assert_eq!(std::fs::read(&foreign).unwrap(), b"someone else's file");
    assert!(simulator.sessions().is_empty());
    assert!(!is_running(IMAGE_NAME, &foreign));
}

#[test]
fn starting_a_game_that_already_has_a_session_returns_that_session() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = common::simulator(stub_root.path());
    let expected = expected_stub_path(&stub_root);
    let first = simulator.start_session(&game()).unwrap();
    assert!(eventually(|| is_running(IMAGE_NAME, &expected)));

    let second = simulator.start_session(&game()).unwrap();

    assert_eq!(second, first);
    assert_eq!(simulator.sessions().len(), 1);
    assert_eq!(count_running(&expected), 1, "no new process was started");

    let variant = KnownGame::new("Tracer Game", "variant.exe");
    assert_eq!(simulator.start_session(&variant).unwrap(), first);
    assert!(!stub_root
        .path()
        .join("Tracer Game")
        .join("variant.exe")
        .exists());
}

#[test]
fn starting_an_alternative_reports_which_session_to_highlight_on_a_repeat() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = common::simulator(stub_root.path());
    let catalog = Catalog::from_json(include_str!("fixtures/detectable.json")).unwrap();
    let alpha = catalog.search("AQ Online")[0];
    let alternative = alpha.with_executable("alphaquest-dx12.exe").unwrap();
    let expected = stub_root.path().join("Alpha Quest/alphaquest-dx12.exe");

    let first = simulator.start_session_with_status(&alternative).unwrap();
    assert!(!first.already_running);
    assert!(eventually(|| is_running("alphaquest-dx12.exe", &expected)));

    let repeat = simulator.start_session_with_status(alpha).unwrap();
    assert!(repeat.already_running);
    assert_eq!(repeat.id, first.id);
    assert_eq!(simulator.sessions().len(), 1);

    simulator.stop_session(repeat.id).unwrap();
    assert!(!expected.exists());
    let restart = simulator.start_session_with_status(alpha).unwrap();
    assert!(!restart.already_running);
    assert_ne!(restart.id, first.id);
}

#[test]
fn sessions_for_different_games_run_in_parallel_and_are_listed_with_elapsed_time() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = common::simulator(stub_root.path());
    let other_stub = other_stub_path(&stub_root);

    let first = simulator.start_session(&game()).unwrap();
    sleep(Duration::from_millis(200));
    let second = simulator.start_session(&other_game()).unwrap();

    assert!(eventually(|| {
        is_running(IMAGE_NAME, &expected_stub_path(&stub_root))
            && is_running(OTHER_IMAGE_NAME, &other_stub)
    }));
    let sessions = simulator.sessions();
    let listed: Vec<_> = sessions
        .iter()
        .map(|s| (s.id, s.game_name.as_str()))
        .collect();
    assert_eq!(listed, [(first, "Tracer Game"), (second, "Other Game")]);
    assert!(sessions[0].elapsed >= sessions[1].elapsed + Duration::from_millis(200));
    sleep(Duration::from_millis(100));
    assert!(simulator.sessions()[1].elapsed >= sessions[1].elapsed + Duration::from_millis(100));
}

#[test]
fn shutting_down_the_core_stops_every_session() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = common::simulator(stub_root.path());
    let first_stub = expected_stub_path(&stub_root);
    let other_stub = other_stub_path(&stub_root);
    simulator.start_session(&game()).unwrap();
    simulator.start_session(&other_game()).unwrap();
    assert!(eventually(|| {
        is_running(IMAGE_NAME, &first_stub) && is_running(OTHER_IMAGE_NAME, &other_stub)
    }));

    drop(simulator);

    assert!(eventually(|| {
        !is_running(IMAGE_NAME, &first_stub) && !is_running(OTHER_IMAGE_NAME, &other_stub)
    }));
    assert!(!first_stub.exists() && !other_stub.exists());
}

#[test]
fn a_session_whose_stub_was_ended_from_outside_is_no_longer_active() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = common::simulator(stub_root.path());
    let expected = expected_stub_path(&stub_root);
    let first = simulator.start_session(&game()).unwrap();
    assert!(eventually(|| is_running(IMAGE_NAME, &expected)));
    kill_processes_running(&expected);

    assert!(simulator.sessions().is_empty());
    assert!(!expected.exists(), "its Stub file is removed");
    let second = simulator.start_session(&game()).unwrap();
    assert_ne!(second, first);
    assert!(eventually(|| is_running(IMAGE_NAME, &expected)));
}
