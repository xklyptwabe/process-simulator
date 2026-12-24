use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

const WINDOWS: &str = "win32";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KnownGame {
    name: String,
    aliases: Vec<String>,
    executables: Vec<String>,
}

impl KnownGame {
    pub fn new(name: impl Into<String>, executable: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            aliases: Vec::new(),
            executables: vec![executable.into()],
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn aliases(&self) -> &[String] {
        &self.aliases
    }

    pub fn executable(&self) -> &str {
        &self.executables[0]
    }

    pub fn executables(&self) -> &[String] {
        &self.executables
    }

    pub fn alternatives(&self) -> &[String] {
        &self.executables[1..]
    }

    pub fn with_executable(&self, executable: &str) -> Option<Self> {
        let chosen = self.executables.iter().position(|e| e == executable)?;
        let mut game = self.clone();
        game.executables[..=chosen].rotate_right(1);
        Some(game)
    }

    fn texts(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.name.as_str()).chain(self.aliases.iter().map(String::as_str))
    }
}

#[derive(Debug, Clone, Default)]
pub struct Catalog {
    games: Vec<KnownGame>,
}

#[derive(Deserialize)]
struct TrimmedGame {
    name: String,
    aliases: Vec<String>,
    executables: Vec<String>,
}

#[derive(Deserialize)]
struct UpstreamGame {
    name: String,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default)]
    executables: Vec<UpstreamExecutable>,
}

#[derive(Deserialize)]
struct UpstreamExecutable {
    name: String,
    os: String,
    #[serde(default)]
    is_launcher: bool,
}

impl Catalog {
    pub fn from_json(json: &str) -> Result<Self> {
        let upstream: Vec<UpstreamGame> =
            serde_json::from_str(json).map_err(Error::InvalidCatalog)?;
        let games = upstream
            .into_iter()
            .filter_map(|game| {
                let executables: Vec<String> = game
                    .executables
                    .into_iter()
                    .filter(|e| e.os == WINDOWS && !e.is_launcher)
                    .map(|e| e.name)
                    .collect();
                (!executables.is_empty()).then_some(KnownGame {
                    name: game.name,
                    aliases: game.aliases,
                    executables,
                })
            })
            .collect();
        Ok(Self { games })
    }

    pub fn from_feed(json: &str) -> Result<Self> {
        let catalog = Self::from_json(json)?;
        if catalog.games.is_empty() {
            return Err(Error::EmptyCatalog);
        }
        Ok(catalog)
    }

    pub(crate) fn from_trimmed_json(json: &str) -> Result<Self> {
        let trimmed: Vec<TrimmedGame> =
            serde_json::from_str(json).map_err(Error::InvalidCatalog)?;
        let games = trimmed
            .into_iter()
            .filter(|game| !game.executables.is_empty())
            .map(|game| KnownGame {
                name: game.name,
                aliases: game.aliases,
                executables: game.executables,
            })
            .collect();
        Ok(Self { games })
    }

    pub fn to_trimmed_json(&self) -> String {
        serde_json::to_string(&self.games).expect("strings always serialise")
    }

    pub fn games(&self) -> &[KnownGame] {
        &self.games
    }

    pub fn search(&self, query: &str) -> Vec<&KnownGame> {
        let query = query.to_lowercase();
        let mut prefix_matches = Vec::new();
        let mut other_matches = Vec::new();
        for game in &self.games {
            let texts: Vec<String> = game.texts().map(str::to_lowercase).collect();
            if texts.iter().any(|t| t.starts_with(&query)) {
                prefix_matches.push(game);
            } else if texts.iter().any(|t| t.contains(&query)) {
                other_matches.push(game);
            }
        }
        prefix_matches.extend(other_matches);
        prefix_matches
    }
}
