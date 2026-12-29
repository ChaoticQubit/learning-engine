use std::process::Child;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::Instant;

use gateway_video::VideoError;
use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessesToUpdate, System};

use crate::limits::{BETWEEN_LOOKS, MOST_UNSEEN};

/// A running program, shared by its reader and the watch on its memory.
pub(crate) type Program = Arc<Mutex<Child>>;

/// Why the watch ended the program, if it did.
pub(crate) type Verdict = Arc<OnceLock<VideoError>>;

pub(crate) fn lock(program: &Mutex<Child>) -> MutexGuard<'_, Child> {
    program.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn end(program: &Mutex<Child>) {
    let mut program = lock(program);
    drop(program.kill());
    drop(program.wait());
}

/// Ends the program as soon as it holds more than `most`, whether or not its
/// output is being read. The watch is over when the program is.
pub(crate) fn watch(program: &Program, most: u64) -> Result<Verdict, VideoError> {
    let mut memory = Memory {
        system: System::new().map_err(|_| VideoError::Failed)?,
        program: Pid::from_u32(lock(program).id()),
        most,
        unseen_since: None,
    };
    let verdict = Verdict::default();
    let (program, told) = (Arc::clone(program), Arc::clone(&verdict));
    let watch = thread::Builder::new().spawn(move || memory.watch(&program, &told));
    watch.map_err(|_| VideoError::Failed)?;
    Ok(verdict)
}

struct Memory {
    system: System,
    program: Pid,
    most: u64,
    unseen_since: Option<Instant>,
}

impl Memory {
    /// The lock is held from the check that the program still runs to the end
    /// of the look, so that its number cannot be given to another one.
    fn watch(&mut self, program: &Mutex<Child>, verdict: &OnceLock<VideoError>) {
        loop {
            let mut running = lock(program);
            if !matches!(running.try_wait(), Ok(None)) {
                return;
            }
            if let Some(why) = self.objection() {
                let _ = verdict.set(why);
                drop(running);
                return end(program);
            }
            drop(running);
            thread::sleep(BETWEEN_LOOKS);
        }
    }

    fn objection(&mut self) -> Option<VideoError> {
        let Some(bytes) = self.held() else {
            let since = *self.unseen_since.get_or_insert_with(Instant::now);
            return (since.elapsed() >= MOST_UNSEEN).then_some(VideoError::Failed);
        };
        self.unseen_since = None;
        (bytes > self.most).then_some(VideoError::TooLarge)
    }

    fn held(&mut self) -> Option<u64> {
        let which = ProcessesToUpdate::Some(std::slice::from_ref(&self.program));
        let memory = ProcessRefreshKind::nothing().with_memory().without_tasks();
        self.system.refresh_processes_specifics(which, true, memory);
        self.system.process(self.program).map(bytes_of)
    }
}

/// The memory a process holds in RAM. Pages the system has compressed or
/// written to disk are not in it.
#[cfg(not(windows))]
fn bytes_of(process: &Process) -> u64 {
    process.memory()
}

/// The larger of what is in RAM and what was set aside for this process alone,
/// which stays counted when Windows writes it to disk.
#[cfg(windows)]
fn bytes_of(process: &Process) -> u64 {
    process.memory().max(process.virtual_memory())
}
