use std::io;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ed25519_dalek::VerifyingKey;
use gate::{PageReader, ReadError, Word};
use wire::Reply;

use crate::running::Running;
use crate::{Folder, Stopped, check, remove};

/// The reader that lives in the installed program. It starts the program on
/// the first call, keeps it, and drops it after any fault.
pub struct Remote {
    folder: Folder,
    key: VerifyingKey,
    limit: Duration,
    running: Mutex<Option<Running>>,
}

impl Remote {
    pub fn new(folder: Folder, key: VerifyingKey, limit: Duration) -> Self {
        Self {
            folder,
            key,
            limit,
            running: Mutex::new(None),
        }
    }

    pub fn process_id(&self) -> Option<u32> {
        self.running().as_ref().map(Running::id)
    }

    /// Closes the input of the program, waits up to `wait`, then kills it.
    pub fn stop(&self, wait: Duration) -> io::Result<Stopped> {
        match self.running().take() {
            Some(program) => program.stop(wait),
            None => Ok(Stopped::NotRunning),
        }
    }

    /// Stops the program and then removes it from the folder.
    pub fn remove(&self, wait: Duration) -> io::Result<()> {
        self.stop(wait)?;
        remove(&self.folder)
    }

    fn running(&self) -> MutexGuard<'_, Option<Running>> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn start(&self) -> Result<Running, ReadError> {
        let not_started = |why: String| ReadError::NotStarted(why);
        let program = check(&self.folder, &self.key).map_err(|why| not_started(why.to_string()))?;
        Running::start(&program).map_err(|why| not_started(why.to_string()))
    }
}

impl PageReader for Remote {
    fn read(&self, path: &Path) -> Result<Vec<Word>, ReadError> {
        let path = path
            .to_str()
            .ok_or_else(|| ReadError::Unreadable("the path is not UTF-8".into()))?;
        let mut running = self.running();
        let mut program = match running.take() {
            Some(program) => program,
            None => self.start()?,
        };
        let reply = program.ask(path, self.limit)?;
        *running = Some(program);
        match reply {
            Reply::Words(words) => Ok(words),
            Reply::Failed(why) => Err(ReadError::Unreadable(why)),
        }
    }
}
