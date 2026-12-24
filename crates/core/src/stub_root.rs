use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::catalog::KnownGame;
use crate::error::{Error, Result};
use crate::json_file;
use crate::stub::STUB_EXE;

pub const MANIFEST_FILE_NAME: &str = ".process-simulator-manifest.json";

const LEADING_MARKER: char = '>';

const FORBIDDEN_IN_NAMES: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

fn remove_file_if_present(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

fn is_forbidden(c: char) -> bool {
    c.is_control() || FORBIDDEN_IN_NAMES.contains(&c)
}

fn is_valid_file_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(is_forbidden)
        && !name.ends_with([' ', '.'])
}

fn folder_name(game_name: &str) -> String {
    let name: String = game_name
        .chars()
        .map(|c| if is_forbidden(c) { '_' } else { c })
        .collect();
    let name = name.trim_end_matches([' ', '.']).trim_start();
    if name.is_empty() {
        "_".to_owned()
    } else {
        name.to_owned()
    }
}

pub(crate) fn ensure_usable(path: &Path) -> Result<()> {
    probe(path).map_err(|reason| Error::UnusableStubRoot {
        path: path.to_path_buf(),
        reason,
    })
}

fn probe(path: &Path) -> io::Result<()> {
    if !path.is_absolute() || path.to_str().is_none() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "an absolute path is required",
        ));
    }
    fs::create_dir_all(path)?;
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let name = format!(".process-simulator-probe-{}-{unique}", std::process::id());
    let file = path.join(format!("{name}.tmp"));
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file)?;
    fs::remove_file(&file)?;
    let folder = path.join(name);
    fs::create_dir(&folder)?;
    fs::remove_dir(&folder)
}

pub struct StubRoot {
    path: PathBuf,
}

#[derive(Default, Serialize, Deserialize)]
struct Manifest {
    files: BTreeSet<String>,
    folders: BTreeSet<String>,
}

impl StubRoot {
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    pub(crate) fn may_hold_leftovers(&self) -> bool {
        !self.path.is_dir() || self.manifest_path().exists()
    }

    pub fn stub_path(&self, game: &KnownGame) -> Result<PathBuf> {
        let executable = game.executable();
        let relative = executable
            .strip_prefix(LEADING_MARKER)
            .unwrap_or(executable);
        let mut path = self.path.join(folder_name(game.name()));
        for component in relative.split(['/', '\\']) {
            if !is_valid_file_name(component) {
                return Err(Error::InvalidExecutableName(executable.to_owned()));
            }
            path.push(component);
        }
        Ok(path)
    }

    pub fn place_stub(&self, game: &KnownGame) -> Result<PathBuf> {
        let file = self.stub_path(game)?;
        ensure_usable(&self.path)?;
        let mut manifest = self.load_manifest()?;

        let created_folders = self.create_parent_folders(&file)?;
        if let Err(e) = self.write_stub(&file) {
            self.remove_folders(&created_folders);
            return Err(e);
        }

        manifest.files.insert(self.relative(&file));
        manifest
            .folders
            .extend(created_folders.iter().map(|f| self.relative(f)));
        if let Err(e) = self.save_manifest(&manifest) {
            let _ = fs::remove_file(&file);
            self.remove_folders(&created_folders);
            return Err(e);
        }
        Ok(file)
    }

    pub fn remove_stub(&self, file: &Path) -> Result<()> {
        let mut manifest = self.load_manifest()?;
        let key = self.relative(file);
        if !manifest.files.contains(&key) {
            return Ok(());
        }
        remove_file_if_present(file)?;
        manifest.files.remove(&key);
        self.sweep_empty_folders(&mut manifest);
        self.save_manifest(&manifest)
    }

    pub fn clean_up_leftovers(&self, active: &[PathBuf]) -> Result<()> {
        let mut manifest = self.load_manifest()?;
        let active: BTreeSet<String> = active.iter().map(|f| self.relative(f)).collect();
        let leftovers: Vec<String> = manifest.files.difference(&active).cloned().collect();
        for leftover in leftovers {
            if remove_file_if_present(&self.path.join(&leftover)).is_ok() {
                manifest.files.remove(&leftover);
            }
        }
        self.sweep_empty_folders(&mut manifest);
        self.save_manifest(&manifest)
    }

    fn write_stub(&self, file: &Path) -> Result<()> {
        let mut handle = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(file)
            .map_err(|e| match e.kind() {
                io::ErrorKind::AlreadyExists => Error::Collision(file.to_path_buf()),
                _ => e.into(),
            })?;
        if let Err(e) = handle.write_all(STUB_EXE) {
            drop(handle);
            let _ = fs::remove_file(file);
            return Err(e.into());
        }
        Ok(())
    }

    fn create_parent_folders(&self, file: &Path) -> Result<Vec<PathBuf>> {
        let mut created = Vec::new();
        let relative = file
            .parent()
            .and_then(|parent| parent.strip_prefix(&self.path).ok())
            .unwrap_or(Path::new(""));
        let mut folder = self.path.clone();
        for component in relative.components() {
            folder.push(component);
            match fs::create_dir(&folder) {
                Ok(()) => created.push(folder.clone()),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists && folder.is_dir() => {}
                Err(e) => {
                    self.remove_folders(&created);
                    return Err(match e.kind() {
                        io::ErrorKind::AlreadyExists => Error::Collision(folder),
                        _ => e.into(),
                    });
                }
            }
        }
        Ok(created)
    }

    fn remove_folders(&self, folders: &[PathBuf]) {
        for folder in folders.iter().rev() {
            let _ = fs::remove_dir(folder);
        }
    }

    fn sweep_empty_folders(&self, manifest: &mut Manifest) {
        // A child's path sorts after its parent's, so reverse order visits children first.
        let recorded: Vec<String> = manifest.folders.iter().rev().cloned().collect();
        for folder in recorded {
            match fs::remove_dir(self.path.join(&folder)) {
                Ok(()) => {
                    manifest.folders.remove(&folder);
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => {
                    manifest.folders.remove(&folder);
                }
                Err(_) => {}
            }
        }
    }

    fn relative(&self, path: &Path) -> String {
        path.strip_prefix(&self.path)
            .unwrap_or(path)
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/")
    }

    fn manifest_path(&self) -> PathBuf {
        self.path.join(MANIFEST_FILE_NAME)
    }

    fn load_manifest(&self) -> Result<Manifest> {
        let path = self.manifest_path();
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Manifest::default()),
            Err(e) => return Err(e.into()),
        };
        let manifest: Manifest =
            serde_json::from_str(&text).map_err(|_| Error::InvalidManifest(path.clone()))?;
        let stays_inside_root = manifest.files.iter().chain(&manifest.folders).all(|entry| {
            Path::new(entry)
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
        });
        if !stays_inside_root {
            return Err(Error::InvalidManifest(path));
        }
        Ok(manifest)
    }

    fn save_manifest(&self, manifest: &Manifest) -> Result<()> {
        let path = self.manifest_path();
        if manifest.files.is_empty() && manifest.folders.is_empty() {
            return match fs::remove_file(&path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e.into()),
                _ => Ok(()),
            };
        }
        Ok(json_file::write(&path, manifest)?)
    }
}
