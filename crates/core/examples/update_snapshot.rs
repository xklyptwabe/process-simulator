use std::path::Path;

use process_simulator_core::{Catalog, Fetcher, HttpFetcher};

// The feed lists about 10,000 games; far fewer means it is broken and must not ship
const MIN_GAMES: usize = 5_000;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let catalog = Catalog::from_json(&HttpFetcher.fetch()?)?;
    if catalog.games().len() < MIN_GAMES {
        return Err("the response lists too few games; the snapshot was left unchanged".into());
    }
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/catalog-snapshot.json");
    std::fs::write(&file, catalog.to_trimmed_json())?;
    println!(
        "{} games written to {}",
        catalog.games().len(),
        file.display()
    );
    Ok(())
}
