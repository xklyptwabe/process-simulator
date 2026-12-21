use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::catalog::KnownGame;
use crate::error::{Error, Result};
use crate::stub_root::StubRoot;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SessionId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionInfo {
    pub id: SessionId,
    pub game_name: String,
    pub elapsed: Duration,
}

struct Session {
    game_name: String,
    stub_file: PathBuf,
    process: Child,
    started: Instant,
}

pub struct Simulator {
    stub_root: StubRoot,
    sessions: BTreeMap<SessionId, Session>,
    next_id: u64,
}

impl Simulator {
    pub fn new(stub_root: impl AsRef<Path>) -> Self {
        Self {
            stub_root: StubRoot::new(stub_root),
            sessions: BTreeMap::new(),
            next_id: 1,
        }
    }

    pub fn start_session(&mut self, game: &KnownGame) -> Result<SessionId> {
        let stub_file = self.stub_root.place_stub(game)?;
        // Null stdio so the Stub does not keep the caller's pipes open.
        let spawned = Command::new(&stub_file)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        let process = match spawned {
            Ok(process) => process,
            Err(e) => {
                let _ = self.stub_root.remove_stub(&stub_file);
                return Err(e.into());
            }
        };

        let id = SessionId(self.next_id);
        self.next_id += 1;
        self.sessions.insert(
            id,
            Session {
                game_name: game.name().to_owned(),
                stub_file,
                process,
                started: Instant::now(),
            },
        );
        Ok(id)
    }

    pub fn stop_session(&mut self, id: SessionId) -> Result<()> {
        let session = self.sessions.remove(&id).ok_or(Error::UnknownSession(id))?;
        session.end(&self.stub_root)
    }

    pub fn clean_up_leftovers(&self) -> Result<()> {
        let active: Vec<PathBuf> = self
            .sessions
            .values()
            .map(|s| s.stub_file.clone())
            .collect();
        self.stub_root.clean_up_leftovers(&active)
    }

    pub fn sessions(&self) -> Vec<SessionInfo> {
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
    fn end(mut self, stub_root: &StubRoot) -> Result<()> {
        let _ = self.process.kill();
        // Windows cannot delete a running executable.
        self.process.wait()?;
        stub_root.remove_stub(&self.stub_file)
    }
}

impl Drop for Simulator {
    fn drop(&mut self) {
        for session in std::mem::take(&mut self.sessions).into_values() {
            let _ = session.end(&self.stub_root);
        }
    }
}
