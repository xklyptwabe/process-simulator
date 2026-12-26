use process_simulator_core::{Catalog, KnownGame};

const FIXTURE: &str = include_str!("fixtures/detectable.json");

fn catalog() -> Catalog {
    Catalog::from_json(FIXTURE).unwrap()
}

fn names<'a>(games: impl IntoIterator<Item = &'a KnownGame>) -> Vec<&'a str> {
    games.into_iter().map(|g| g.name()).collect()
}

#[test]
fn only_games_with_a_playable_windows_executable_are_known_games() {
    let catalog = catalog();

    assert_eq!(
        names(catalog.games()),
        [
            "Alpha Quest",
            "Launched Game",
            "Beta Quest Reloaded",
            "Gamma Ray"
        ]
    );
}

fn game<'a>(catalog: &'a Catalog, name: &str) -> &'a KnownGame {
    catalog
        .games()
        .iter()
        .find(|g| g.name() == name)
        .unwrap_or_else(|| panic!("{name} is a Known Game"))
}

#[test]
fn the_default_executable_skips_launchers_and_other_platforms() {
    let catalog = catalog();

    assert_eq!(
        game(&catalog, "Launched Game").executable(),
        "launchedgame.exe"
    );
    assert!(game(&catalog, "Launched Game").alternatives().is_empty());
}

#[test]
fn a_game_with_several_executables_exposes_the_rest_as_alternatives() {
    let catalog = catalog();
    let alpha = game(&catalog, "Alpha Quest");

    assert_eq!(alpha.executable(), "alphaquest.exe");
    assert_eq!(alpha.alternatives(), ["alphaquest-dx12.exe"]);
}

#[test]
fn search_matches_names_ignoring_case_anywhere_in_the_text() {
    let catalog = catalog();

    assert_eq!(names(catalog.search("RAY")), ["Gamma Ray"]);
    assert_eq!(names(catalog.search("HA QU")), ["Alpha Quest"]);
}

#[test]
fn search_matches_aliases() {
    let catalog = catalog();

    assert_eq!(names(catalog.search("zeta")), ["Launched Game"]);
    assert_eq!(names(catalog.search("legends")), ["Launched Game"]);
}

#[test]
fn search_does_not_return_games_outside_the_catalog() {
    let catalog = catalog();

    assert!(catalog.search("mac only").is_empty());
    assert!(catalog.search("launcher only").is_empty());
    assert!(catalog.search("nothing matches this").is_empty());
}

#[test]
fn results_starting_with_the_query_come_before_other_matches() {
    let catalog = catalog();

    assert_eq!(
        names(catalog.search("quest")),
        ["Gamma Ray", "Alpha Quest", "Beta Quest Reloaded"]
    );
}

#[test]
fn a_relative_path_in_an_executable_name_is_kept_as_is() {
    let catalog = catalog();

    assert_eq!(game(&catalog, "Gamma Ray").executable(), "bin/gammaray.exe");
}

#[test]
fn malformed_json_is_rejected() {
    assert!(Catalog::from_json("{ not a catalog").is_err());
    assert!(Catalog::from_json(r#"{"name": "not an array"}"#).is_err());
}

#[test]
fn the_trimmed_form_keeps_only_names_aliases_and_windows_executables() {
    let trimmed: serde_json::Value = serde_json::from_str(&catalog().to_trimmed_json()).unwrap();

    assert_eq!(
        trimmed[1],
        serde_json::json!({
            "name": "Launched Game",
            "aliases": ["Zeta Legends"],
            "executables": ["launchedgame.exe"]
        })
    );
}

#[test]
fn an_alternative_executable_can_be_chosen_for_a_known_game() {
    let catalog = catalog();
    let alpha = game(&catalog, "Alpha Quest");

    let chosen = alpha.with_executable("alphaquest-dx12.exe").unwrap();

    assert_eq!(chosen.name(), "Alpha Quest");
    assert_eq!(chosen.executable(), "alphaquest-dx12.exe");
    assert_eq!(chosen.alternatives(), ["alphaquest.exe"]);
    assert!(alpha.with_executable("someoneelse.exe").is_none());
}
