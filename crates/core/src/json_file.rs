use std::fs;
use std::io;
use std::path::Path;

use serde::Serialize;

pub(crate) fn write(path: &Path, value: &impl Serialize) -> io::Result<()> {
    write_text(path, &serde_json::to_string_pretty(value)?)
}

pub(crate) fn write_text(path: &Path, text: &str) -> io::Result<()> {
    // Per process, so two running instances never write the same temporary file
    let temporary = path.with_extension(format!("json.{}.tmp", std::process::id()));
    fs::write(&temporary, text)?;
    fs::rename(&temporary, path)
}
