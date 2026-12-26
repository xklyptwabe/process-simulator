mod common;

use process_simulator_core::stub_root::MANIFEST_FILE_NAME;
use process_simulator_core::{Error, KnownGame};
use tempfile::TempDir;

use common::{eventually, is_running, kill_processes_running};

#[test]
fn relative_path_in_the_executable_name_becomes_subfolders_under_the_game_folder() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = common::simulator(stub_root.path());
    let game = KnownGame::new("Gmad", "bin/gmad.exe");

    simulator.start_session(&game).unwrap();

    let expected = stub_root.path().join("Gmad").join("bin").join("gmad.exe");
    assert!(expected.is_file(), "Stub file placed at {expected:?}");
    assert!(
        eventually(|| is_running("gmad.exe", &expected)),
        "the process runs from the reproduced relative path"
    );
}

#[test]
fn a_leading_marker_is_not_part_of_the_created_file_name() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = common::simulator(stub_root.path());
    let game = KnownGame::new("Marked", ">game.exe");

    simulator.start_session(&game).unwrap();

    let expected = stub_root.path().join("Marked").join("game.exe");
    assert!(expected.is_file(), "Stub file placed at {expected:?}");
    assert!(!stub_root.path().join("Marked").join(">game.exe").exists());
}

#[test]
fn a_foreign_file_at_the_target_is_reported_as_a_collision_naming_the_file() {
    let stub_root = TempDir::new().unwrap();
    let foreign = stub_root.path().join("Gmad").join("bin").join("gmad.exe");
    std::fs::create_dir_all(foreign.parent().unwrap()).unwrap();
    std::fs::write(&foreign, b"someone else's file").unwrap();
    let mut simulator = common::simulator(stub_root.path());

    let error = simulator
        .start_session(&KnownGame::new("Gmad", "bin/gmad.exe"))
        .unwrap_err();

    match &error {
        Error::Collision(path) => assert_eq!(path, &foreign),
        other => panic!("expected a collision, got {other:?}"),
    }
    assert!(error.to_string().contains("gmad.exe"), "{error}");
    assert_eq!(std::fs::read(&foreign).unwrap(), b"someone else's file");
}

#[test]
fn a_foreign_file_where_a_folder_is_needed_is_reported_as_a_collision() {
    let stub_root = TempDir::new().unwrap();
    let foreign = stub_root.path().join("Gmad");
    std::fs::write(&foreign, b"someone else's file").unwrap();
    let mut simulator = common::simulator(stub_root.path());

    let error = simulator
        .start_session(&KnownGame::new("Gmad", "bin/gmad.exe"))
        .unwrap_err();

    match &error {
        Error::Collision(path) => assert_eq!(path, &foreign),
        other => panic!("expected a collision, got {other:?}"),
    }
    assert_eq!(std::fs::read(&foreign).unwrap(), b"someone else's file");
    assert!(simulator.sessions().is_empty());
}

fn entries_in(folder: &std::path::Path) -> Vec<std::ffi::OsString> {
    let mut names: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    names.sort();
    names
}

#[test]
fn saving_the_manifest_preserves_a_foreign_file_at_the_temporary_path() {
    let root = TempDir::new().unwrap();
    let foreign = root
        .path()
        .join(MANIFEST_FILE_NAME)
        .with_extension(format!("json.{}.tmp", std::process::id()));
    std::fs::write(&foreign, b"mine").unwrap();
    let mut simulator = common::simulator(root.path());

    let id = simulator
        .start_session(&KnownGame::new("Game", "game.exe"))
        .unwrap();
    simulator.stop_session(id).unwrap();

    assert_eq!(std::fs::read(&foreign).unwrap(), b"mine");
    assert_eq!(entries_in(root.path()).len(), 1);
}

#[test]
fn stopping_a_session_leaves_nothing_of_the_app_behind_in_the_stub_root() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = common::simulator(stub_root.path());
    let id = simulator
        .start_session(&KnownGame::new("Gmad", "bin/gmad.exe"))
        .unwrap();

    simulator.stop_session(id).unwrap();

    assert!(
        entries_in(stub_root.path()).is_empty(),
        "no Stub, folders or manifest remain: {:?}",
        entries_in(stub_root.path())
    );
}

#[test]
fn stopping_a_session_keeps_folders_and_files_it_did_not_create() {
    let stub_root = TempDir::new().unwrap();
    let game_folder = stub_root.path().join("Gmad");
    std::fs::create_dir_all(game_folder.join("bin")).unwrap();
    std::fs::write(game_folder.join("readme.txt"), b"mine").unwrap();
    std::fs::write(stub_root.path().join("other.txt"), b"mine too").unwrap();
    let mut simulator = common::simulator(stub_root.path());
    let id = simulator
        .start_session(&KnownGame::new("Gmad", "bin/gmad.exe"))
        .unwrap();

    simulator.stop_session(id).unwrap();

    assert!(game_folder.join("bin").is_dir(), "pre-existing folder kept");
    assert_eq!(
        std::fs::read(game_folder.join("readme.txt")).unwrap(),
        b"mine"
    );
    assert_eq!(
        std::fs::read(stub_root.path().join("other.txt")).unwrap(),
        b"mine too"
    );
    assert!(!game_folder.join("bin").join("gmad.exe").exists());
}

fn crash_leaving(stub_root: &TempDir, game: &KnownGame) -> std::path::PathBuf {
    let mut simulator = common::simulator(stub_root.path());
    simulator.start_session(game).unwrap();
    let stub = stub_root.path().join(game.name()).join(game.executable());
    assert!(eventually(|| is_running(
        stub.file_name().unwrap().to_str().unwrap(),
        &stub
    )));
    std::mem::forget(simulator);
    kill_processes_running(&stub);
    assert!(stub.is_file(), "the crashed run left its Stub behind");
    stub
}

#[test]
fn leftovers_of_a_crashed_run_are_removed_at_startup() {
    let stub_root = TempDir::new().unwrap();
    let stub = crash_leaving(&stub_root, &KnownGame::new("Gmad", "bin/gmad.exe"));

    let simulator = common::simulator(stub_root.path());
    simulator.clean_up_leftovers().unwrap();

    assert!(!stub.exists(), "the leftover Stub is removed");
    assert!(
        entries_in(stub_root.path()).is_empty(),
        "folders and manifest it created are gone too: {:?}",
        entries_in(stub_root.path())
    );
}

#[test]
fn startup_cleanup_keeps_a_foreign_file_that_replaced_a_recorded_stub() {
    let stub_root = TempDir::new().unwrap();
    let game = KnownGame::new("Gmad", "bin/gmad.exe");
    let stub = crash_leaving(&stub_root, &game);
    std::fs::remove_file(&stub).unwrap();
    std::fs::write(&stub, b"replacement").unwrap();

    let mut simulator = common::simulator(stub_root.path());
    simulator.clean_up_leftovers().unwrap();

    assert_eq!(std::fs::read(&stub).unwrap(), b"replacement");
    assert!(matches!(
        simulator.start_session(&game),
        Err(Error::Collision(_))
    ));
    assert!(!stub_root.path().join(MANIFEST_FILE_NAME).exists());
}

#[test]
fn a_path_only_manifest_cannot_authorise_deleting_a_users_copy_of_the_stub() {
    let root = TempDir::new().unwrap();
    let game = root.path().join("Game");
    std::fs::create_dir(&game).unwrap();
    let copy = game.join("game.exe");
    std::fs::write(&copy, process_simulator_core::stub::STUB_EXE).unwrap();
    std::fs::write(
        root.path().join(MANIFEST_FILE_NAME),
        br#"{"files":["Game/game.exe"],"folders":["Game"]}"#,
    )
    .unwrap();

    let result = common::simulator(root.path()).clean_up_leftovers();

    assert!(matches!(result, Err(Error::Collision(path)) if path == copy));
    assert_eq!(
        std::fs::read(copy).unwrap(),
        process_simulator_core::stub::STUB_EXE
    );
}

#[test]
fn startup_cleanup_never_deletes_foreign_files_in_the_stub_root() {
    let stub_root = TempDir::new().unwrap();
    let game_folder = stub_root.path().join("Gmad");
    std::fs::create_dir_all(&game_folder).unwrap();
    std::fs::write(game_folder.join("readme.txt"), b"mine").unwrap();
    std::fs::write(game_folder.join("gmad.exe.bak"), b"mine too").unwrap();
    std::fs::write(stub_root.path().join("other.txt"), b"also mine").unwrap();
    let stub = crash_leaving(&stub_root, &KnownGame::new("Gmad", "bin/gmad.exe"));

    let simulator = common::simulator(stub_root.path());
    simulator.clean_up_leftovers().unwrap();

    assert!(!stub.exists());
    assert_eq!(
        std::fs::read(game_folder.join("readme.txt")).unwrap(),
        b"mine"
    );
    assert_eq!(
        std::fs::read(game_folder.join("gmad.exe.bak")).unwrap(),
        b"mine too"
    );
    assert_eq!(
        std::fs::read(stub_root.path().join("other.txt")).unwrap(),
        b"also mine"
    );
}

#[test]
fn startup_cleanup_does_not_remove_files_when_nothing_was_recorded() {
    let stub_root = TempDir::new().unwrap();
    let unrecorded = stub_root.path().join("Gmad").join("bin").join("gmad.exe");
    std::fs::create_dir_all(unrecorded.parent().unwrap()).unwrap();
    std::fs::write(&unrecorded, b"not recorded anywhere").unwrap();

    let simulator = common::simulator(stub_root.path());
    simulator.clean_up_leftovers().unwrap();

    assert_eq!(
        std::fs::read(&unrecorded).unwrap(),
        b"not recorded anywhere"
    );
}

#[test]
fn startup_cleanup_leaves_active_sessions_alone() {
    let stub_root = TempDir::new().unwrap();
    let mut simulator = common::simulator(stub_root.path());
    let game = KnownGame::new("Gmad", "bin/gmad.exe");
    let id = simulator.start_session(&game).unwrap();
    let stub = stub_root.path().join("Gmad").join("bin").join("gmad.exe");

    simulator.clean_up_leftovers().unwrap();

    assert!(stub.is_file());
    assert!(is_running("gmad.exe", &stub));
    simulator.stop_session(id).unwrap();
    assert!(entries_in(stub_root.path()).is_empty());
}

#[test]
fn an_unreadable_manifest_blocks_sessions_and_cleanup_without_deleting_anything() {
    let stub_root = TempDir::new().unwrap();
    let manifest = stub_root.path().join(MANIFEST_FILE_NAME);
    std::fs::write(&manifest, b"not json").unwrap();
    let mut simulator = common::simulator(stub_root.path());

    let started = simulator.start_session(&KnownGame::new("Gmad", "gmad.exe"));
    let cleaned = simulator.clean_up_leftovers();

    assert!(
        matches!(started, Err(Error::InvalidManifest(_))),
        "{started:?}"
    );
    assert!(
        matches!(cleaned, Err(Error::InvalidManifest(_))),
        "{cleaned:?}"
    );
    assert_eq!(std::fs::read(&manifest).unwrap(), b"not json");
    assert_eq!(
        entries_in(stub_root.path()).len(),
        1,
        "nothing else was created"
    );
}

#[test]
fn a_manifest_entry_pointing_outside_the_stub_root_is_never_deleted() {
    let outer = TempDir::new().unwrap();
    let stub_root = outer.path().join("root");
    std::fs::create_dir(&stub_root).unwrap();
    let outside = outer.path().join("outside.txt");
    std::fs::write(&outside, b"not part of the Stub Root").unwrap();
    std::fs::write(
        stub_root.join(MANIFEST_FILE_NAME),
        br#"{"files":["../outside.txt"],"folders":[]}"#,
    )
    .unwrap();

    let simulator = common::simulator(&stub_root);
    let cleaned = simulator.clean_up_leftovers();

    assert!(
        matches!(cleaned, Err(Error::InvalidManifest(_))),
        "{cleaned:?}"
    );
    assert_eq!(
        std::fs::read(&outside).unwrap(),
        b"not part of the Stub Root"
    );
}

fn make_junction(link: &std::path::Path, outside: &TempDir) {
    let junction = std::process::Command::new("cmd")
        .args(["/d", "/c", "mklink", "/J"])
        .arg(link)
        .arg(outside.path())
        .output()
        .unwrap();
    assert!(junction.status.success(), "{junction:?}");
}

#[test]
fn a_junction_under_the_stub_root_cannot_redirect_a_session() {
    let root = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    let link = root.path().join("Game");
    make_junction(&link, &outside);

    let mut simulator = common::simulator(root.path());
    let started = simulator.start_session(&KnownGame::new("Game", "bin/game.exe"));
    assert!(matches!(started, Err(Error::Collision(path)) if path == link));
    assert!(entries_in(outside.path()).is_empty());
}

#[test]
fn cleanup_rejects_a_recorded_folder_replaced_by_a_junction() {
    let root = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    let stub = crash_leaving(&root, &KnownGame::new("Game", "bin/game.exe"));
    let game = root.path().join("Game");
    std::fs::rename(game.join("bin"), outside.path().join("bin")).unwrap();
    std::fs::remove_dir(&game).unwrap();
    make_junction(&game, &outside);

    let result = common::simulator(root.path()).clean_up_leftovers();

    assert!(matches!(result, Err(Error::InvalidManifest(_))));
    assert!(stub.is_file());
    assert!(outside.path().join("bin/game.exe").is_file());
}

#[test]
fn an_executable_name_cannot_place_a_stub_outside_the_stub_root() {
    let outer = TempDir::new().unwrap();
    let stub_root = outer.path().join("root");
    let mut simulator = common::simulator(&stub_root);

    for executable in [
        "../escape.exe",
        "bin/../../escape.exe",
        "C:/escape.exe",
        "/escape.exe",
    ] {
        let error = simulator
            .start_session(&KnownGame::new("Gmad", executable))
            .unwrap_err();
        assert!(
            matches!(error, Error::InvalidExecutableName(_)),
            "{executable}: {error:?}"
        );
    }

    assert!(!outer.path().join("escape.exe").exists());
    assert!(!outer.path().join("root").join("escape.exe").exists());
    assert!(simulator.sessions().is_empty());
}

#[test]
fn games_with_the_same_windows_folder_name_can_run_independently() {
    let root = TempDir::new().unwrap();
    let mut simulator = common::simulator(root.path());
    let first = simulator
        .start_session(&KnownGame::new("Game: Demo", "bin/game.exe"))
        .unwrap();
    let second = simulator
        .start_session(&KnownGame::new("Game? DEMO", "bin/game.exe"))
        .unwrap();
    let stubs: Vec<_> = entries_in(root.path())
        .iter()
        .map(|name| root.path().join(name).join("bin/game.exe"))
        .filter(|path| path.is_file())
        .collect();
    assert_eq!(stubs.len(), 2);
    assert!(eventually(|| stubs
        .iter()
        .all(|stub| is_running("game.exe", stub))));

    simulator.stop_session(first).unwrap();
    assert_eq!(stubs.iter().filter(|stub| stub.exists()).count(), 1);
    simulator.stop_session(second).unwrap();
    assert!(entries_in(root.path()).is_empty());
}

#[test]
fn a_game_name_that_is_not_a_valid_folder_name_still_gets_one_folder_under_the_stub_root() {
    for name in ["Half-Life: Alyx?", "Who/What\\Where", "..", "Trailing dot."] {
        let stub_root = TempDir::new().unwrap();
        let mut simulator = common::simulator(stub_root.path());

        let id = simulator
            .start_session(&KnownGame::new(name, "bin/game.exe"))
            .unwrap_or_else(|e| panic!("{name}: {e}"));

        let folders: Vec<_> = entries_in(stub_root.path())
            .into_iter()
            .filter(|entry| stub_root.path().join(entry).is_dir())
            .collect();
        assert_eq!(folders.len(), 1, "{name}: {folders:?}");
        simulator.stop_session(id).unwrap();
        assert!(entries_in(stub_root.path()).is_empty(), "{name}");
    }
}
