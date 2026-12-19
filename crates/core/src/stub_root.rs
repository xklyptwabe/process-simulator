use std::path::{Path, PathBuf};

use crate::catalog::KnownGame;

pub fn stub_path(stub_root: &Path, game: &KnownGame) -> PathBuf {
    stub_root.join(game.name()).join(game.executable())
}
