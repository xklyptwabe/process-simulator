use std::io;
use std::path::PathBuf;

const APP_FOLDER: &str = "process-simulator";

pub(crate) fn under(variable: &str) -> io::Result<PathBuf> {
    std::env::var_os(variable)
        .map(|base| PathBuf::from(base).join(APP_FOLDER))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("{variable} is not set")))
}
