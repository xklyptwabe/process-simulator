use std::fmt;
use std::path::PathBuf;

use crate::localisation::Language;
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
        f.write_str(&Language::English.messages().error(self))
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
