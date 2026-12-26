mod common;

use std::path::Path;

use process_simulator_core::{Error, KnownGame, Language, SettingsStore, Simulator};
use tempfile::TempDir;

#[test]
fn a_fresh_install_follows_the_os_locale_with_english_as_fallback() {
    assert_eq!(Language::from_locale("uk-UA"), Language::Ukrainian);
    assert_eq!(Language::from_locale("uk"), Language::Ukrainian);
    assert_eq!(Language::from_locale("en-GB"), Language::English);
    assert_eq!(Language::from_locale("fr-FR"), Language::English);
    assert_eq!(Language::from_locale(""), Language::English);

    let folder = TempDir::new().unwrap();
    let settings = SettingsStore::new(folder.path().join("settings.json"), folder.path());
    assert_eq!(settings.language().unwrap(), Language::system());
}

#[test]
fn the_language_override_survives_restarts_and_stub_root_changes() {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("settings.json");
    let chosen = folder.path().join("chosen");
    let open = || SettingsStore::new(&file, folder.path());

    open().set_language(Language::Ukrainian).unwrap();
    open().set_stub_root(&chosen).unwrap();
    assert_eq!(open().language().unwrap(), Language::Ukrainian);

    open().set_language(Language::English).unwrap();
    assert_eq!(open().language().unwrap(), Language::English);
    assert_eq!(open().stub_root().unwrap(), chosen);
}

#[test]
fn an_unsupported_language_does_not_invalidate_the_saved_stub_root() {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("settings.json");
    let chosen = folder.path().join("chosen");
    let settings = SettingsStore::new(&file, folder.path());
    let saved = serde_json::json!({ "language": "fr", "stub_root": chosen });
    std::fs::write(&file, saved.to_string()).unwrap();

    assert_eq!(settings.language().unwrap(), Language::English);
    settings.set_language(Language::Ukrainian).unwrap();
    assert_eq!(settings.stub_root().unwrap(), chosen);
}

#[test]
fn a_fresh_install_uses_the_default_stub_root() {
    let folder = TempDir::new().unwrap();
    let default_root = folder.path().join("local").join("stubs");
    let settings = SettingsStore::new(folder.path().join("settings.json"), &default_root);

    assert_eq!(settings.stub_root().unwrap(), default_root);
}

#[test]
fn a_valid_stub_root_is_returned_after_reloading_settings() {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("roaming").join("settings.json");
    let default_root = folder.path().join("default");
    let chosen = folder.path().join("not yet there").join("stubs");

    SettingsStore::new(&file, &default_root)
        .set_stub_root(&chosen)
        .unwrap();

    let reloaded = SettingsStore::new(&file, &default_root);
    assert_eq!(reloaded.stub_root().unwrap(), chosen);
    assert!(chosen.is_dir(), "a missing Stub Root is created");
    assert_eq!(
        std::fs::read_dir(&chosen).unwrap().count(),
        0,
        "validation leaves nothing behind"
    );
}

fn assert_rejected(unusable: &Path) {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("settings.json");
    let previous = folder.path().join("previous");
    let settings = SettingsStore::new(&file, folder.path().join("default"));
    settings.set_stub_root(&previous).unwrap();

    let error = settings.set_stub_root(unusable).unwrap_err();

    match &error {
        Error::UnusableStubRoot { path, .. } => assert_eq!(path, unusable),
        other => panic!("expected an unusable Stub Root, got {other:?}"),
    }
    let reloaded = SettingsStore::new(&file, folder.path().join("default"));
    assert_eq!(reloaded.stub_root().unwrap(), previous);
}

#[test]
fn a_stub_root_that_cannot_be_created_is_rejected() {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("a-file");
    std::fs::write(&file, b"").unwrap();

    assert_rejected(&file);
    assert_rejected(&file.join("below"));
}

#[test]
fn a_stub_root_that_is_not_writable_is_rejected() {
    let folder = TempDir::new().unwrap();
    let locked = common::ReadOnlyFolder::new(folder.path().join("locked"), "WD,AD");

    assert_rejected(locked.path());
}

#[test]
fn a_stub_root_that_refuses_game_folders_is_rejected() {
    let folder = TempDir::new().unwrap();
    let locked = common::ReadOnlyFolder::new(folder.path().join("locked"), "AD");

    assert_rejected(locked.path());
}

#[test]
fn a_relative_stub_root_is_rejected() {
    assert_rejected(Path::new(""));
    assert_rejected(Path::new("relative-stubs"));
}

#[test]
fn settings_the_store_does_not_know_about_survive_a_save() {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("settings.json");
    std::fs::write(&file, r#"{ "future_option": true }"#).unwrap();
    let settings = SettingsStore::new(&file, folder.path().join("default"));

    settings.set_stub_root(folder.path().join("stubs")).unwrap();

    let saved: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(saved["future_option"], true);
}

#[test]
fn corrupt_settings_are_reported_and_replaced_by_the_next_choice() {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("settings.json");
    std::fs::write(&file, b"not json").unwrap();
    let settings = SettingsStore::new(&file, folder.path().join("default"));

    let error = settings.stub_root().unwrap_err();
    assert!(
        matches!(&error, Error::InvalidSettings(path) if path == &file),
        "{error:?}"
    );

    let chosen = folder.path().join("stubs");
    settings.set_stub_root(&chosen).unwrap();
    assert_eq!(settings.stub_root().unwrap(), chosen);
}

fn game() -> KnownGame {
    KnownGame::new("Settings Game", "settings-game.exe")
}

#[test]
fn with_an_unusable_saved_stub_root_no_session_starts() {
    let folder = TempDir::new().unwrap();
    let chosen = folder.path().join("stubs");
    let settings = SettingsStore::new(folder.path().join("settings.json"), folder.path());
    settings.set_stub_root(&chosen).unwrap();
    std::fs::remove_dir(&chosen).unwrap();
    std::fs::write(&chosen, b"now a file").unwrap();
    let mut simulator = Simulator::new(settings);

    let error = simulator.start_session(&game()).unwrap_err();

    assert!(
        matches!(&error, Error::UnusableStubRoot { path, .. } if path == &chosen),
        "{error:?}"
    );
    assert!(error.to_string().contains("Stub Root"), "{error}");
    assert!(simulator.sessions().is_empty());
}

#[test]
fn changing_the_stub_root_applies_to_new_sessions_and_old_ones_still_clean_up() {
    let folder = TempDir::new().unwrap();
    let old_root = folder.path().join("old");
    let new_root = folder.path().join("new");
    let settings = SettingsStore::new(folder.path().join("settings.json"), &old_root);
    let mut simulator = Simulator::new(settings);
    let first = simulator.start_session(&game()).unwrap();

    simulator.settings().set_stub_root(&new_root).unwrap();
    simulator
        .start_session(&KnownGame::new("Later Game", "later-game.exe"))
        .unwrap();

    assert!(new_root.join("Later Game").join("later-game.exe").is_file());
    simulator.stop_session(first).unwrap();
    assert_eq!(std::fs::read_dir(&old_root).unwrap().count(), 0);
}

#[test]
fn settings_that_are_not_text_are_replaced_by_the_next_choice() {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("settings.json");
    std::fs::write(&file, [0xff, 0xfe, 0x00]).unwrap();
    let settings = SettingsStore::new(&file, folder.path().join("default"));
    assert!(matches!(
        settings.stub_root().unwrap_err(),
        Error::InvalidSettings(_)
    ));

    let chosen = folder.path().join("stubs");
    settings.set_stub_root(&chosen).unwrap();

    assert_eq!(settings.stub_root().unwrap(), chosen);
}

#[test]
fn cleanup_reports_a_collision_in_a_previous_stub_root_and_continues() {
    let folder = TempDir::new().unwrap();
    let old = folder.path().join("old");
    let settings = SettingsStore::new(folder.path().join("settings.json"), &old);
    std::fs::create_dir_all(old.join("Game")).unwrap();
    let file = old.join("Game/game.exe");
    std::fs::write(&file, b"mine").unwrap();
    std::fs::write(
        old.join(process_simulator_core::stub_root::MANIFEST_FILE_NAME),
        br#"{"files":["Game/game.exe"],"folders":["Game"]}"#,
    )
    .unwrap();
    let second = folder.path().join("second");
    settings.set_stub_root(&second).unwrap();
    let simulator = Simulator::new(settings);
    let leftover = second.join("Settings Game/settings-game.exe");
    process_simulator_core::stub_root::StubRoot::new(&second)
        .place_stub(&game())
        .unwrap();
    simulator
        .settings()
        .set_stub_root(folder.path().join("third"))
        .unwrap();

    let result = simulator.clean_up_leftovers();

    assert!(matches!(result, Err(Error::Collision(path)) if path == file));
    assert_eq!(std::fs::read(file).unwrap(), b"mine");
    assert!(!leftover.exists());
}

#[test]
fn leftovers_in_a_previously_chosen_stub_root_are_cleaned_up_at_the_next_start() {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("settings.json");
    let old_root = folder.path().join("old");
    let stub = old_root.join("Settings Game").join("settings-game.exe");
    let mut crashed = Simulator::new(SettingsStore::new(&file, &old_root));
    crashed.start_session(&game()).unwrap();
    crashed
        .settings()
        .set_stub_root(folder.path().join("new"))
        .unwrap();
    std::mem::forget(crashed);
    common::kill_processes_running(&stub);

    Simulator::new(SettingsStore::new(&file, &old_root))
        .clean_up_leftovers()
        .unwrap();

    assert_eq!(std::fs::read_dir(&old_root).unwrap().count(), 0);
}
