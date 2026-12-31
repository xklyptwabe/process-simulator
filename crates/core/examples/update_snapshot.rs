use std::io;
use std::path::Path;

use process_simulator_core::{Catalog, Fetcher, HttpFetcher};

// The feed lists about 10,000 games; far fewer means it is broken and must not ship
const MIN_GAMES: usize = 5_000;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/catalog-snapshot.json");
    update_snapshot(&file, HttpFetcher.fetch())
}

fn update_snapshot(
    file: &Path,
    response: io::Result<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let catalog = Catalog::from_json(&response?)?;
    if catalog.games().len() < MIN_GAMES {
        return Err("the response lists too few games; the snapshot was left unchanged".into());
    }
    let snapshot = catalog.to_trimmed_json();
    if std::fs::read_to_string(file).is_ok_and(|current| current == snapshot) {
        println!("Catalog snapshot unchanged");
        return Ok(());
    }
    std::fs::write(file, snapshot)?;
    println!(
        "{} games written to {}",
        catalog.games().len(),
        file.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::NamedTempFile;

    fn reviewed_snapshot() -> NamedTempFile {
        let file = NamedTempFile::new().unwrap();
        fs::write(file.path(), "reviewed").unwrap();
        file
    }

    fn assert_preserved(response: io::Result<String>) {
        let file = reviewed_snapshot();

        assert!(update_snapshot(file.path(), response).is_err());
        assert_eq!(fs::read_to_string(file.path()).unwrap(), "reviewed");
    }

    #[test]
    fn a_small_feed_leaves_the_reviewed_snapshot_intact() {
        assert_preserved(Ok(include_str!("../tests/fixtures/detectable.json").into()));
    }

    #[test]
    fn invalid_input_leaves_the_reviewed_snapshot_intact() {
        assert_preserved(Ok("not JSON".into()));
    }

    #[test]
    fn an_outage_leaves_the_reviewed_snapshot_intact() {
        assert_preserved(Err(io::ErrorKind::NotConnected.into()));
    }

    #[test]
    fn a_valid_feed_updates_the_snapshot_only_once() {
        let file = reviewed_snapshot();
        let games: Vec<_> = (0..5_000)
            .map(|i| {
                serde_json::json!({
                    "name": format!("Game {i}"),
                    "executables": [{"name": "game.exe", "os": "win32"}]
                })
            })
            .collect();
        let feed = serde_json::to_string(&games).unwrap();
        update_snapshot(file.path(), Ok(feed.clone())).unwrap();
        let snapshot: Vec<serde_json::Value> =
            serde_json::from_slice(&fs::read(file.path()).unwrap()).unwrap();
        assert_eq!(snapshot.len(), 5_000);
        assert_eq!(snapshot[0]["executables"][0], "game.exe");

        let stamp = std::time::SystemTime::UNIX_EPOCH;
        file.as_file().set_modified(stamp).unwrap();
        update_snapshot(file.path(), Ok(feed)).unwrap();
        assert_eq!(
            fs::metadata(file.path()).unwrap().modified().unwrap(),
            stamp
        );
    }
}
