use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::catalog::KnownGame;
use crate::error::{Error, Result};
use crate::job::{KillOnCloseJob, StubProcess};
use crate::settings::SettingsStore;
use crate::stub_root::StubRoot;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SessionId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionStart {
    pub id: SessionId,
    pub already_running: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionInfo {
    pub id: SessionId,
    pub game_name: String,
    pub elapsed: Duration,
}

struct Session {
    game_name: String,
    stub_root: StubRoot,
    stub_file: PathBuf,
    process: StubProcess,
    started: Instant,
}

pub struct Simulator {
    settings: SettingsStore,
    sessions: BTreeMap<SessionId, Session>,
    next_id: u64,
    job: Option<KillOnCloseJob>,
}

impl Simulator {
    pub fn new(settings: SettingsStore) -> Self {
        Self {
            settings,
            sessions: BTreeMap::new(),
            next_id: 1,
            job: None,
        }
    }

    pub fn settings(&self) -> &SettingsStore {
        &self.settings
    }

    pub fn start_session(&mut self, game: &KnownGame) -> Result<SessionId> {
        Ok(self.start_session_with_status(game)?.id)
    }

    pub fn start_session_with_status(&mut self, game: &KnownGame) -> Result<SessionStart> {
        self.end_exited_sessions();
        let existing = self
            .sessions
            .iter()
            .find(|(_, s)| s.game_name == game.name());
        if let Some((&id, _)) = existing {
            return Ok(SessionStart {
                id,
                already_running: true,
            });
        }

        let stub_root = self.current_stub_root()?;
        let active = self.sessions.values().map(|s| s.stub_file.as_path());
        let (stub_file, guard) = stub_root.place_for_session(game, active)?;
        let launched = self.launch(&stub_file);
        drop(guard);
        let process = match launched {
            Ok(process) => process,
            Err(e) => {
                let _ = stub_root.remove_stub(&stub_file);
                return Err(e);
            }
        };

        let id = SessionId(self.next_id);
        self.next_id += 1;
        self.sessions.insert(
            id,
            Session {
                game_name: game.name().to_owned(),
                stub_root,
                stub_file,
                process,
                started: Instant::now(),
            },
        );
        Ok(SessionStart {
            id,
            already_running: false,
        })
    }

    fn end_exited_sessions(&mut self) {
        let exited: Vec<SessionId> = self
            .sessions
            .iter()
            .filter_map(|(&id, s)| s.process.exited().then_some(id))
            .collect();
        for id in exited {
            let _ = self.stop_session(id);
        }
    }

    fn launch(&mut self, stub_file: &Path) -> Result<StubProcess> {
        let job = match &mut self.job {
            Some(job) => job,
            slot => slot.insert(KillOnCloseJob::new()?),
        };
        Ok(job.launch(stub_file)?)
    }

    pub fn stop_session(&mut self, id: SessionId) -> Result<()> {
        let session = self.sessions.remove(&id).ok_or(Error::UnknownSession(id))?;
        session.end()
    }

    pub fn clean_up_leftovers(&self) -> Result<()> {
        let active: Vec<PathBuf> = self
            .sessions
            .values()
            .map(|s| s.stub_file.clone())
            .collect();
        let mut result = self.current_stub_root()?.clean_up_leftovers(&active);
        for path in self.settings.previous_stub_roots()? {
            let previous = StubRoot::new(&path);
            let cleanup = previous.clean_up_leftovers(&active);
            if cleanup.is_ok() && !previous.may_hold_leftovers() {
                result = result.and(self.settings.forget_stub_root(&path));
            }
            result = result.and(cleanup);
        }
        result
    }

    fn current_stub_root(&self) -> Result<StubRoot> {
        Ok(StubRoot::new(self.settings.stub_root()?))
    }

    pub fn sessions(&mut self) -> Vec<SessionInfo> {
        self.end_exited_sessions();
        self.sessions
            .iter()
            .map(|(id, s)| SessionInfo {
                id: *id,
                game_name: s.game_name.clone(),
                elapsed: s.started.elapsed(),
            })
            .collect()
    }
}

impl Session {
    fn end(self) -> Result<()> {
        self.process.stop()?;
        self.stub_root.remove_stub(&self.stub_file)
    }
}

impl Drop for Simulator {
    fn drop(&mut self) {
        for session in std::mem::take(&mut self.sessions).into_values() {
            let _ = session.end();
        }
    }
}
