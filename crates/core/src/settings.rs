use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::app_folder;
use crate::error::{Error, Result};
use crate::json_file;
use crate::localisation::Language;
use crate::stub_root;

pub struct SettingsStore {
    file: PathBuf,
    default_stub_root: PathBuf,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stub_root: Option<PathBuf>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    previous_stub_roots: BTreeSet<PathBuf>,
    #[serde(flatten)]
    other: Map<String, Value>,
}

impl SettingsStore {
    pub fn new(file: impl AsRef<Path>, default_stub_root: impl AsRef<Path>) -> Self {
        Self {
            file: file.as_ref().to_path_buf(),
            default_stub_root: default_stub_root.as_ref().to_path_buf(),
        }
    }

    pub fn for_current_user() -> Result<Self> {
        Ok(Self::new(
            app_folder::under("APPDATA")?.join("settings.json"),
            app_folder::under("LOCALAPPDATA")?.join("stubs"),
        ))
    }

    pub fn language(&self) -> Result<Language> {
        Ok(self
            .load()?
            .language
            .as_deref()
            .map(Language::from_locale)
            .unwrap_or_else(Language::system))
    }

    pub fn set_language(&self, language: Language) -> Result<()> {
        let mut settings = self.load()?;
        settings.language = Some(language.code().to_owned());
        self.save(&settings)
    }

    pub fn stub_root(&self) -> Result<PathBuf> {
        let settings = self.load()?;
        Ok(settings
            .stub_root
            .unwrap_or_else(|| self.default_stub_root.clone()))
    }

    pub fn set_stub_root(&self, stub_root: impl AsRef<Path>) -> Result<()> {
        let stub_root = stub_root.as_ref();
        stub_root::ensure_usable(stub_root)?;
        let mut settings = match self.load() {
            Err(Error::InvalidSettings(_)) => Settings::default(),
            loaded => loaded?,
        };
        let previous = settings
            .stub_root
            .replace(stub_root.to_path_buf())
            .unwrap_or_else(|| self.default_stub_root.clone());
        settings.previous_stub_roots.insert(previous);
        settings.previous_stub_roots.remove(stub_root);
        self.save(&settings)
    }

    pub(crate) fn previous_stub_roots(&self) -> Result<BTreeSet<PathBuf>> {
        Ok(self.load()?.previous_stub_roots)
    }

    pub(crate) fn forget_stub_root(&self, stub_root: &Path) -> Result<()> {
        let mut settings = self.load()?;
        settings.previous_stub_roots.remove(stub_root);
        self.save(&settings)
    }

    fn load(&self) -> Result<Settings> {
        let text = match fs::read_to_string(&self.file) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Settings::default()),
            Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                return Err(Error::InvalidSettings(self.file.clone()))
            }
            Err(e) => return Err(e.into()),
        };
        serde_json::from_str(&text).map_err(|_| Error::InvalidSettings(self.file.clone()))
    }

    fn save(&self, settings: &Settings) -> Result<()> {
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder)?;
        }
        Ok(json_file::write(&self.file, settings)?)
    }
}
