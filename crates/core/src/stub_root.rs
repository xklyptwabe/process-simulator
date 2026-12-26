mod ownership;

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;

use crate::catalog::KnownGame;
use crate::error::{Error, Result};
use crate::json_file;
use ownership::FileStamp;

pub const MANIFEST_FILE_NAME: &str = ".process-simulator-manifest.json";

const LEADING_MARKER: char = '>';

const FORBIDDEN_IN_NAMES: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

fn is_forbidden(c: char) -> bool {
    c.is_control() || FORBIDDEN_IN_NAMES.contains(&c)
}

fn is_redirected(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(info) => Ok(info.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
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
    #[serde(deserialize_with = "ownership::read_entries")]
    files: BTreeMap<String, Option<FileStamp>>,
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
        self.path_in_folder(game, &folder_name(game.name()))
    }

    fn path_in_folder(&self, game: &KnownGame, folder: &str) -> Result<PathBuf> {
        let executable = game.executable();
        let relative = executable
            .strip_prefix(LEADING_MARKER)
            .unwrap_or(executable);
        let mut path = self.path.join(folder);
        for component in relative.split(['/', '\\']) {
            if !is_valid_file_name(component) {
                return Err(Error::InvalidExecutableName(executable.to_owned()));
            }
            path.push(component);
        }
        Ok(path)
    }

    pub fn place_stub(&self, game: &KnownGame) -> Result<PathBuf> {
        self.place_for_session(game, std::iter::empty())
            .map(|(path, _)| path)
    }

    pub(crate) fn place_for_session<'a>(
        &self,
        game: &KnownGame,
        active: impl Iterator<Item = &'a Path>,
    ) -> Result<(PathBuf, File)> {
        let occupied: BTreeSet<_> = active
            .filter_map(|path| path.strip_prefix(&self.path).ok()?.iter().next())
            .map(|name| name.to_string_lossy().to_lowercase())
            .collect();
        let base = folder_name(game.name());
        let mut folder = base.clone();
        let mut number = 2;
        while occupied.contains(&folder.to_lowercase()) {
            folder = format!("{base} ({number})");
            number += 1;
        }
        let file = self.path_in_folder(game, &folder)?;
        ensure_usable(&self.path)?;
        let mut manifest = self.load_manifest()?;

        let created_folders = self.create_parent_folders(&file)?;
        let mut stamp =
            ownership::create(&file).inspect_err(|_| self.remove_folders(&created_folders))?;
        // Keep a record for the next cleanup even if Windows temporarily blocks reopening the Stub.
        let guard = ownership::lock_for_launch(&file, &mut stamp);
        manifest.files.insert(self.relative(&file), Some(stamp));
        manifest
            .folders
            .extend(created_folders.iter().map(|f| self.relative(f)));
        if let Err(e) = self.save_manifest(&manifest) {
            drop(guard);
            let _ = ownership::remove(&file, Some(stamp));
            self.remove_folders(&created_folders);
            return Err(e);
        }
        Ok((file, guard?))
    }

    pub fn remove_stub(&self, file: &Path) -> Result<()> {
        let mut manifest = self.load_manifest()?;
        let key = self.relative(file);
        let Some(&stamp) = manifest.files.get(&key) else {
            return Ok(());
        };
        ownership::remove(&self.path.join(&key), stamp)?;
        manifest.files.remove(&key);
        self.sweep_empty_folders(&mut manifest);
        self.save_manifest(&manifest)
    }

    pub fn clean_up_leftovers(&self, active: &[PathBuf]) -> Result<()> {
        let mut manifest = self.load_manifest()?;
        let active: BTreeSet<String> = active.iter().map(|f| self.relative(f)).collect();
        let mut collision = None;
        manifest.files.retain(|key, stamp| {
            if active.contains(key) {
                return true;
            }
            match ownership::remove(&self.path.join(key), *stamp) {
                Ok(()) => false,
                Err(e @ Error::Collision(_)) => {
                    collision.get_or_insert(e);
                    false
                }
                Err(_) => true,
            }
        });
        self.sweep_empty_folders(&mut manifest);
        self.save_manifest(&manifest)?;
        collision.map_or(Ok(()), Err)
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
                Err(e)
                    if e.kind() == io::ErrorKind::AlreadyExists
                        && !is_redirected(&folder)?
                        && folder.is_dir() => {}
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
            if manifest
                .files
                .keys()
                .any(|file| Path::new(file).starts_with(&folder))
            {
                continue;
            }
            match fs::remove_dir(self.path.join(&folder)) {
                Ok(()) => {
                    manifest.folders.remove(&folder);
                }
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty
                    ) =>
                {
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
        if is_redirected(&path)? {
            return Err(Error::InvalidManifest(path));
        }
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Manifest::default()),
            Err(e) => return Err(e.into()),
        };
        let manifest: Manifest =
            serde_json::from_str(&text).map_err(|_| Error::InvalidManifest(path.clone()))?;
        for entry in manifest.files.keys().chain(&manifest.folders) {
            let mut target = self.path.clone();
            for part in entry.split('/') {
                if !is_valid_file_name(part) {
                    return Err(Error::InvalidManifest(path));
                }
                target.push(part);
                if is_redirected(&target)? {
                    return Err(Error::InvalidManifest(path));
                }
            }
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
