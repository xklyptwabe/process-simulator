use std::io::{self, ErrorKind};
use std::path::Path;
use std::sync::LazyLock;

use serde::Deserialize;
use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
use windows_sys::Win32::System::SystemServices::LOCALE_NAME_MAX_LENGTH;

use crate::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    Ukrainian,
}

impl Language {
    pub const ALL: [Self; 2] = [Self::English, Self::Ukrainian];

    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Ukrainian => "uk",
        }
    }

    pub fn messages(self) -> &'static Messages {
        static EN: LazyLock<Messages> =
            LazyLock::new(|| serde_json::from_str(include_str!("../assets/en.json")).unwrap());
        static UK: LazyLock<Messages> =
            LazyLock::new(|| serde_json::from_str(include_str!("../assets/uk.json")).unwrap());
        match self {
            Self::English => &EN,
            Self::Ukrainian => &UK,
        }
    }

    pub fn from_locale(locale: &str) -> Self {
        let code = locale.split(['-', '_']).next().unwrap_or_default();
        Self::ALL
            .into_iter()
            .find(|language| language.code().eq_ignore_ascii_case(code))
            .unwrap_or(Self::English)
    }

    pub fn system() -> Self {
        let mut name = [0; LOCALE_NAME_MAX_LENGTH as usize];
        // SAFETY: the buffer holds the supplied number of UTF-16 units, including the terminator.
        let length = unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), name.len() as i32) };
        if length == 0 {
            return Self::English;
        }
        Self::from_locale(&String::from_utf16_lossy(&name[..length as usize - 1]))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Messages {
    pub title: &'static str,
    pub missing_app_folders: &'static str,
    pub window_failed: &'static str,
    pub settings: &'static str,
    pub back: &'static str,
    pub language: &'static str,
    pub language_name: &'static str,
    pub stub_root: &'static str,
    pub stub_root_hint: &'static str,
    pub choose_folder: &'static str,
    pub new_session: &'static str,
    pub start: &'static str,
    pub search_games: &'static str,
    pub no_matches: &'static str,
    pub active_sessions: &'static str,
    pub no_sessions: &'static str,
    pub stop: &'static str,
    pub root_unavailable: &'static str,
    pub catalog_not_saved: &'static str,
    pub catalog_outdated: &'static str,
    unknown_session: &'static str,
    invalid_catalog: &'static str,
    empty_catalog: &'static str,
    invalid_manifest: &'static str,
    invalid_executable: &'static str,
    invalid_settings: &'static str,
    collision: &'static str,
    unusable_stub_root: &'static str,
    refresh_failed: &'static str,
    save_failed: &'static str,
    access_denied: &'static str,
    not_found: &'static str,
    invalid_path: &'static str,
    invalid_data: &'static str,
    timeout: &'static str,
    io_error: &'static str,
    system_error: &'static str,
}

impl Messages {
    pub fn error(&self, error: &Error) -> String {
        match error {
            Error::Io(e) => self.io_reason(e),
            Error::UnknownSession(id) => self.unknown_session.replace("{id}", &id.0.to_string()),
            Error::InvalidCatalog(_) => self.invalid_catalog.to_owned(),
            Error::CatalogRefresh(e) => format!("{} {}", self.refresh_failed, self.io_reason(e)),
            Error::CatalogNotSaved(e) => format!("{} {}", self.save_failed, self.io_reason(e)),
            Error::EmptyCatalog => self.empty_catalog.to_owned(),
            Error::InvalidManifest(path) => with_path(self.invalid_manifest, path),
            Error::InvalidExecutableName(name) => self.invalid_executable.replace("{name}", name),
            Error::UnusableStubRoot { path, reason } => format!(
                "{} {}",
                with_path(self.unusable_stub_root, path),
                self.io_reason(reason)
            ),
            Error::InvalidSettings(path) => with_path(self.invalid_settings, path),
            Error::Collision(path) => with_path(self.collision, path),
        }
    }

    fn io_reason(&self, error: &io::Error) -> String {
        let reason = match error.kind() {
            ErrorKind::PermissionDenied => self.access_denied,
            ErrorKind::NotFound => self.not_found,
            ErrorKind::AlreadyExists | ErrorKind::InvalidInput | ErrorKind::NotADirectory => {
                self.invalid_path
            }
            ErrorKind::InvalidData => self.invalid_data,
            ErrorKind::TimedOut => self.timeout,
            _ => self.io_error,
        };
        match error.raw_os_error() {
            Some(code) => format!(
                "{reason} {}",
                self.system_error.replace("{code}", &code.to_string())
            ),
            None => reason.to_owned(),
        }
    }
}

fn with_path(template: &str, path: &Path) -> String {
    template.replace("{path}", &path.to_string_lossy())
}
