use std::fs;
use std::io;
use std::path::Path;

use serde::Serialize;

pub(crate) fn write(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, serde_json::to_string_pretty(value)?)?;
    fs::rename(&temporary, path)
}
