use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime};

use crate::app_folder;
use crate::catalog::Catalog;
use crate::error::{Error, Result};
use crate::json_file;

const MAX_CACHE_AGE: Duration = Duration::from_secs(24 * 60 * 60);

const SNAPSHOT: &str = include_str!("../assets/catalog-snapshot.json");

pub trait Fetcher: Send + Sync + 'static {
    fn fetch(&self) -> io::Result<String>;
}

struct Download {
    catalog: Catalog,
    cache_error: Option<Error>,
}

pub struct CatalogStore {
    cache_file: PathBuf,
    fetcher: Arc<dyn Fetcher>,
    catalog: Catalog,
    refresh: Option<Receiver<Result<Download>>>,
    refresh_error: Option<Error>,
}

impl CatalogStore {
    pub fn load(cache_file: impl AsRef<Path>, fetcher: impl Fetcher) -> Self {
        let cache_file = cache_file.as_ref().to_path_buf();
        let cached = read_catalog(&cache_file);
        let stale = cached.is_none() || !is_fresh(&cache_file);
        let mut store = Self {
            cache_file,
            fetcher: Arc::new(fetcher),
            catalog: cached.unwrap_or_else(snapshot),
            refresh: None,
            refresh_error: None,
        };
        if stale {
            store.refresh();
        }
        store
    }

    pub fn for_current_user(fetcher: impl Fetcher) -> Result<Self> {
        let cache_file = app_folder::under("LOCALAPPDATA")?.join("catalog.json");
        Ok(Self::load(cache_file, fetcher))
    }

    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    pub fn refresh_error(&self) -> Option<&Error> {
        self.refresh_error.as_ref()
    }

    pub fn refresh(&mut self) {
        if self.is_refreshing() {
            return;
        }
        let (sender, receiver) = channel();
        let fetcher = Arc::clone(&self.fetcher);
        let cache_file = self.cache_file.clone();
        thread::spawn(move || {
            let _ = sender.send(download(&*fetcher, &cache_file));
        });
        self.refresh = Some(receiver);
    }

    pub fn is_refreshing(&self) -> bool {
        self.refresh.is_some()
    }

    pub fn poll(&mut self) {
        let Some(refresh) = &self.refresh else { return };
        match refresh.try_recv() {
            Ok(outcome) => self.finish(outcome),
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => self.finish(Err(refresh_died())),
        }
    }

    pub fn wait_for_refresh(&mut self) {
        let Some(refresh) = &self.refresh else { return };
        let outcome = refresh.recv().unwrap_or_else(|_| Err(refresh_died()));
        self.finish(outcome);
    }

    fn finish(&mut self, outcome: Result<Download>) {
        self.refresh = None;
        match outcome {
            Ok(download) => {
                self.catalog = download.catalog;
                self.refresh_error = download.cache_error;
            }
            Err(e) => self.refresh_error = Some(e),
        }
    }
}

fn refresh_died() -> Error {
    Error::CatalogRefresh(io::Error::other("the refresh stopped unexpectedly"))
}

fn download(fetcher: &dyn Fetcher, cache_file: &Path) -> Result<Download> {
    let json = fetcher.fetch().map_err(Error::CatalogRefresh)?;
    let catalog = Catalog::from_feed(&json).map_err(|e| {
        Error::CatalogRefresh(io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
    })?;
    let cache_error = write_cache(cache_file, &catalog)
        .err()
        .map(Error::CatalogNotSaved);
    Ok(Download {
        catalog,
        cache_error,
    })
}

fn write_cache(file: &Path, catalog: &Catalog) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    json_file::write_text(file, &catalog.to_trimmed_json())
}

fn read_catalog(file: &Path) -> Option<Catalog> {
    let catalog = Catalog::from_trimmed_json(&fs::read_to_string(file).ok()?).ok()?;
    (!catalog.games().is_empty()).then_some(catalog)
}

fn snapshot() -> Catalog {
    Catalog::from_trimmed_json(SNAPSHOT).expect("the bundled snapshot is checked by tests")
}

fn is_fresh(file: &Path) -> bool {
    fs::metadata(file)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age < MAX_CACHE_AGE)
}
