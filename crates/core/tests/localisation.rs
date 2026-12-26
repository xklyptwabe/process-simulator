use std::collections::BTreeMap;

use process_simulator_core::{Error, Language, SettingsStore};
use tempfile::TempDir;

#[test]
fn english_and_ukrainian_resources_have_exactly_the_same_keys_and_placeholders() {
    let en: BTreeMap<String, String> =
        serde_json::from_str(include_str!("../assets/en.json")).unwrap();
    let uk: BTreeMap<String, String> =
        serde_json::from_str(include_str!("../assets/uk.json")).unwrap();
    assert_eq!(en.keys().collect::<Vec<_>>(), uk.keys().collect::<Vec<_>>());
    for (key, value) in &en {
        assert!(
            !value.trim().is_empty() && !uk[key].trim().is_empty(),
            "{key}"
        );
        assert_eq!(placeholders(value), placeholders(&uk[key]), "{key}");
    }
    assert_eq!(Language::English.messages().settings, "Settings");
    assert_eq!(Language::Ukrainian.messages().settings, "Налаштування");
}

fn placeholders(value: &str) -> Vec<&str> {
    value
        .split('{')
        .skip(1)
        .map(|part| part.split_once('}').unwrap().0)
        .collect()
}

#[test]
fn system_errors_are_explained_in_the_selected_language() {
    let error = Error::Io(std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        "Access denied",
    ));
    assert_eq!(
        Language::Ukrainian.messages().error(&error),
        "У доступі відмовлено."
    );

    let error = Error::Io(std::io::Error::from_raw_os_error(5));
    assert_eq!(
        Language::English.messages().error(&error),
        "Access denied. Windows error 5."
    );
}

#[test]
fn an_existing_error_can_be_shown_in_either_language_with_its_path() {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("settings.json");
    std::fs::write(&file, "bad json").unwrap();
    let error = SettingsStore::new(&file, folder.path())
        .stub_root()
        .unwrap_err();

    let english = Language::English.messages().error(&error);
    let ukrainian = Language::Ukrainian.messages().error(&error);
    assert!(english.contains("settings file"), "{english}");
    assert!(ukrainian.contains("файл налаштувань"), "{ukrainian}");
    assert!(english.contains(file.to_str().unwrap()));
    assert!(ukrainian.contains(file.to_str().unwrap()));
}
