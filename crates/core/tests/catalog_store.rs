use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime};

use process_simulator_core::{CatalogStore, Error, Fetcher};
use tempfile::TempDir;

#[derive(Clone)]
struct FakeFetcher {
    response: Option<String>,
    calls: Arc<AtomicUsize>,
}

impl FakeFetcher {
    fn serving(game: &str) -> Self {
        let body = format!(
            r#"[{{"name": "{game}", "executables": [{{"name": "game.exe", "os": "win32"}}]}}]"#
        );
        Self::responding(Some(body))
    }

    fn offline() -> Self {
        Self::responding(None)
    }

    fn responding(response: Option<String>) -> Self {
        Self {
            response,
            calls: Arc::default(),
        }
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl Fetcher for FakeFetcher {
    fn fetch(&self) -> io::Result<String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.response
            .clone()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "no network"))
    }
}

fn settled(cache: &Path, fetcher: &FakeFetcher) -> CatalogStore {
    let mut store = CatalogStore::load(cache, fetcher.clone());
    store.wait_for_refresh();
    store
}

fn names(store: &CatalogStore) -> Vec<&str> {
    store.catalog().games().iter().map(|g| g.name()).collect()
}

#[test]
fn a_fresh_cache_is_used_without_fetching() {
    let folder = TempDir::new().unwrap();
    let cache = folder.path().join("local").join("catalog.json");
    settled(&cache, &FakeFetcher::serving("Cached Game"));

    let fetcher = FakeFetcher::serving("Newer Game");
    let store = settled(&cache, &fetcher);

    assert_eq!(names(&store), ["Cached Game"]);
    assert_eq!(fetcher.calls(), 0);
}

fn age(cache: &Path, age: Duration) {
    std::fs::File::options()
        .write(true)
        .open(cache)
        .unwrap()
        .set_modified(SystemTime::now() - age)
        .unwrap();
}

const HOUR: Duration = Duration::from_secs(60 * 60);

struct HeldFetcher(Mutex<Receiver<()>>, FakeFetcher);

impl Fetcher for HeldFetcher {
    fn fetch(&self) -> io::Result<String> {
        self.0.lock().unwrap().recv().unwrap();
        self.1.fetch()
    }
}

#[test]
fn a_cache_older_than_24_hours_is_served_at_once_and_replaced_in_the_background() {
    let folder = TempDir::new().unwrap();
    let cache = folder.path().join("catalog.json");
    settled(&cache, &FakeFetcher::serving("Cached Game"));
    age(&cache, 25 * HOUR);

    let (release, held) = channel();
    let mut store = CatalogStore::load(
        &cache,
        HeldFetcher(Mutex::new(held), FakeFetcher::serving("Newer Game")),
    );
    assert_eq!(names(&store), ["Cached Game"]);
    assert!(store.is_refreshing());

    release.send(()).unwrap();
    store.wait_for_refresh();

    assert_eq!(names(&store), ["Newer Game"]);
    assert!(!store.is_refreshing());
    let reloaded = settled(&cache, &FakeFetcher::offline());
    assert_eq!(names(&reloaded), ["Newer Game"]);
}

#[test]
fn a_cache_younger_than_24_hours_is_not_refreshed() {
    let folder = TempDir::new().unwrap();
    let cache = folder.path().join("catalog.json");
    settled(&cache, &FakeFetcher::serving("Cached Game"));
    age(&cache, 23 * HOUR);

    let fetcher = FakeFetcher::serving("Newer Game");
    let store = settled(&cache, &fetcher);

    assert_eq!(names(&store), ["Cached Game"]);
    assert_eq!(fetcher.calls(), 0);
}

fn assert_refresh_fails_and_keeps_the_cache(fetcher: FakeFetcher) {
    let folder = TempDir::new().unwrap();
    let cache = folder.path().join("catalog.json");
    settled(&cache, &FakeFetcher::serving("Cached Game"));
    age(&cache, 25 * HOUR);

    let store = settled(&cache, &fetcher);

    assert_eq!(names(&store), ["Cached Game"]);
    assert!(
        matches!(store.refresh_error(), Some(Error::CatalogRefresh(_))),
        "{:?}",
        store.refresh_error()
    );
    let reloaded = settled(&cache, &FakeFetcher::offline());
    assert_eq!(names(&reloaded), ["Cached Game"]);
}

#[test]
fn without_a_network_the_cached_catalog_keeps_working_and_the_failure_is_exposed() {
    assert_refresh_fails_and_keeps_the_cache(FakeFetcher::offline());
}

#[test]
fn an_unusable_response_does_not_replace_the_cache() {
    for body in ["<html>captive portal</html>", "[]"] {
        assert_refresh_fails_and_keeps_the_cache(FakeFetcher::responding(Some(body.into())));
    }
}

#[test]
fn a_successful_refresh_clears_an_earlier_failure() {
    let folder = TempDir::new().unwrap();
    let cache = folder.path().join("catalog.json");
    let fetcher = FlakyFetcher(AtomicUsize::new(0));
    let mut store = CatalogStore::load(&cache, fetcher);
    store.wait_for_refresh();
    assert!(store.refresh_error().is_some());

    store.refresh();
    store.wait_for_refresh();

    assert!(store.refresh_error().is_none());
    assert_eq!(names(&store), ["Recovered Game"]);
}

struct FlakyFetcher(AtomicUsize);

impl Fetcher for FlakyFetcher {
    fn fetch(&self) -> io::Result<String> {
        match self.0.fetch_add(1, Ordering::SeqCst) {
            0 => FakeFetcher::offline().fetch(),
            _ => FakeFetcher::serving("Recovered Game").fetch(),
        }
    }
}

#[test]
fn a_first_run_without_a_network_uses_the_bundled_snapshot() {
    let folder = TempDir::new().unwrap();
    let cache = folder.path().join("catalog.json");

    let store = settled(&cache, &FakeFetcher::offline());

    assert!(store.catalog().games().len() > 1000);
    assert!(store.refresh_error().is_some());
}

#[test]
fn a_damaged_cache_falls_back_to_the_snapshot_and_is_refreshed() {
    let folder = TempDir::new().unwrap();
    let cache = folder.path().join("catalog.json");
    std::fs::write(&cache, "not json").unwrap();

    let offline = settled(&cache, &FakeFetcher::offline());
    assert!(offline.catalog().games().len() > 1000);

    let online = settled(&cache, &FakeFetcher::serving("Newer Game"));
    assert_eq!(names(&online), ["Newer Game"]);
}

#[test]
fn polling_takes_over_a_finished_refresh_without_blocking() {
    let folder = TempDir::new().unwrap();
    let cache = folder.path().join("catalog.json");
    settled(&cache, &FakeFetcher::serving("Cached Game"));
    age(&cache, 25 * HOUR);
    let (release, held) = channel();
    let mut store = CatalogStore::load(
        &cache,
        HeldFetcher(Mutex::new(held), FakeFetcher::serving("Newer Game")),
    );

    store.poll();
    assert_eq!(names(&store), ["Cached Game"]);
    release.send(()).unwrap();

    let deadline = Instant::now() + Duration::from_secs(10);
    while store.is_refreshing() && Instant::now() < deadline {
        sleep(Duration::from_millis(10));
        store.poll();
    }
    assert_eq!(names(&store), ["Newer Game"]);
}

#[test]
fn a_cache_without_games_is_treated_as_damaged() {
    let folder = TempDir::new().unwrap();
    let cache = folder.path().join("catalog.json");
    std::fs::write(&cache, "[]").unwrap();

    let store = settled(&cache, &FakeFetcher::serving("Newer Game"));

    assert_eq!(names(&store), ["Newer Game"]);
}

#[test]
fn a_refreshed_catalog_that_cannot_be_saved_is_used_and_reported_as_such() {
    let folder = TempDir::new().unwrap();
    let cache = folder.path().join("catalog.json");
    std::fs::create_dir(&cache).unwrap();

    let store = settled(&cache, &FakeFetcher::serving("Newer Game"));

    assert_eq!(names(&store), ["Newer Game"]);
    assert!(
        matches!(store.refresh_error(), Some(Error::CatalogNotSaved(_))),
        "{:?}",
        store.refresh_error()
    );
}
