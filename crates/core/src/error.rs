use std::fmt;
use std::path::PathBuf;

use crate::session::SessionId;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    UnknownSession(SessionId),
    InvalidCatalog(serde_json::Error),
    CatalogRefresh(std::io::Error),
    CatalogNotSaved(std::io::Error),
    EmptyCatalog,
    Collision(PathBuf),
    InvalidManifest(PathBuf),
    InvalidExecutableName(String),
    UnusableStubRoot {
        path: PathBuf,
        reason: std::io::Error,
    },
    InvalidSettings(PathBuf),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "{e}"),
            Error::UnknownSession(id) => write!(f, "no active session {}", id.0),
            Error::InvalidCatalog(e) => write!(f, "invalid catalog: {e}"),
            Error::CatalogRefresh(e) => write!(f, "the catalog could not be refreshed: {e}"),
            Error::CatalogNotSaved(e) => {
                write!(f, "the catalog was refreshed but could not be saved: {e}")
            }
            Error::EmptyCatalog => write!(f, "the catalog lists no games"),
            Error::InvalidManifest(path) => write!(
                f,
                "the manifest {} is unreadable; delete it to continue (files the app created earlier will then have to be removed by hand)",
                path.display()
            ),
            Error::InvalidExecutableName(name) => {
                write!(f, "the executable name {name:?} cannot be used as a file path")
            }
            Error::UnusableStubRoot { path, reason } => write!(
                f,
                "the folder {} cannot be used as the Stub Root: {reason}",
                path.display()
            ),
            Error::InvalidSettings(path) => write!(
                f,
                "the settings file {} is unreadable; choose the Stub Root again to replace it",
                path.display()
            ),
            Error::Collision(path) => write!(
                f,
                "{} already exists and is not recorded as created by this app; it was left untouched",
                path.display()
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) | Error::CatalogRefresh(e) | Error::CatalogNotSaved(e) => Some(e),
            Error::InvalidCatalog(e) => Some(e),
            Error::UnusableStubRoot { reason, .. } => Some(reason),
            Error::EmptyCatalog
            | Error::InvalidSettings(_)
            | Error::UnknownSession(_)
            | Error::Collision(_)
            | Error::InvalidManifest(_)
            | Error::InvalidExecutableName(_) => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
