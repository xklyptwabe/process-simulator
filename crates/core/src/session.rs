use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::catalog::KnownGame;
use crate::error::{Error, Result};
use crate::stub::STUB_EXE;
use crate::stub_root::stub_path;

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
    stub_root: PathBuf,
    sessions: BTreeMap<SessionId, Session>,
    next_id: u64,
}

impl Simulator {
    pub fn new(stub_root: impl AsRef<Path>) -> Self {
        Self {
            stub_root: stub_root.as_ref().to_path_buf(),
            sessions: BTreeMap::new(),
            next_id: 1,
        }
    }

    pub fn start_session(&mut self, game: &KnownGame) -> Result<SessionId> {
        let stub_file = stub_path(&self.stub_root, game);
        if let Some(dir) = stub_file.parent() {
            fs::create_dir_all(dir)?;
        }
        // create_new: never overwrite a file we did not create.
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&stub_file)?;
        if let Err(e) = file.write_all(STUB_EXE) {
            drop(file);
            let _ = fs::remove_file(&stub_file);
            return Err(e.into());
        }
        drop(file);
        // Null stdio so the Stub does not keep the caller's pipes open.
        let spawned = Command::new(&stub_file)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        let process = match spawned {
            Ok(process) => process,
            Err(e) => {
                let _ = fs::remove_file(&stub_file);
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
        session.end()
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
    fn end(mut self) -> Result<()> {
        let _ = self.process.kill();
        // Windows cannot delete a running executable.
        self.process.wait()?;
        fs::remove_file(&self.stub_file)?;
        Ok(())
    }
}

impl Drop for Simulator {
    fn drop(&mut self) {
        for session in std::mem::take(&mut self.sessions).into_values() {
            let _ = session.end();
        }
    }
}
