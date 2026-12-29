use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Mutex, PoisonError};
use std::thread::{Builder, scope};
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::frame;

/// One start at a time: where pipes cannot be made private in one step, a
/// process started at the same moment could keep those of another open.
static STARTING: Mutex<()> = Mutex::new(());

/// The pipes of a process. `longest` is the most bytes one answer may have.
pub(crate) struct Pipes {
    input: ChildStdin,
    output: ChildStdout,
    longest: usize,
}

impl Pipes {
    pub(crate) fn send(&mut self, bytes: &[u8]) -> io::Result<()> {
        frame::write(&mut self.input, bytes)
    }

    pub(crate) fn ask(&mut self, question: &impl Serialize) -> io::Result<()> {
        frame::write_value(&mut self.input, question)
    }

    pub(crate) fn bytes(&mut self) -> io::Result<Vec<u8>> {
        frame::read(&mut self.output, self.longest)
    }

    pub(crate) fn value<T: DeserializeOwned>(&mut self) -> io::Result<T> {
        frame::read_value(&mut self.output, self.longest)
    }
}

/// A started program. Dropping it ends the program.
pub(crate) struct Process {
    child: Child,
    pipes: Pipes,
}

impl Process {
    pub(crate) fn start(program: &Path, words: &[OsString], longest: usize) -> io::Result<Self> {
        let mut command = Command::new(program);
        command.args(words).stderr(Stdio::null());
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        keep_apart(&mut command);
        pass_on_only_what_it_needs(&mut command);
        let turn = STARTING.lock().unwrap_or_else(PoisonError::into_inner);
        let mut child = command.spawn()?;
        drop(turn);
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            end(&mut child);
            return Err(io::ErrorKind::BrokenPipe.into());
        };
        let pipes = Pipes {
            input,
            output,
            longest,
        };
        Ok(Self { child, pipes })
    }

    /// Runs `talk` on the pipes and ends the program when it takes more than
    /// `limit`, which also ends a read or a write that waits for it.
    pub(crate) fn within<T>(
        &mut self,
        limit: Duration,
        talk: impl FnOnce(&mut Pipes) -> io::Result<T>,
    ) -> io::Result<T> {
        let Self { child, pipes } = self;
        scope(|scope| {
            let (done, finished) = channel::<()>();
            let watch = Builder::new();
            let watch =
                watch.spawn_scoped(scope, move || end_when_late(child, &finished, limit))?;
            let said = talk(pipes);
            drop(done);
            match watch.join() {
                Ok(false) => said,
                _ => Err(io::ErrorKind::TimedOut.into()),
            }
        })
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        end(&mut self.child);
    }
}

/// Ends the program unless `done` is dropped within `limit`, and says whether
/// it did.
fn end_when_late(child: &mut Child, done: &Receiver<()>, limit: Duration) -> bool {
    let late = done.recv_timeout(limit) == Err(RecvTimeoutError::Timeout);
    if late {
        end(child);
    }
    late
}

/// Both fail only when the program is gone already.
fn end(child: &mut Child) {
    drop(child.kill());
    drop(child.wait());
}

/// The process reads a file of a stranger, so it gets none of the variables of
/// the app, except those without which the system cannot run it.
fn pass_on_only_what_it_needs(command: &mut Command) {
    let needed: &[&str] = if cfg!(windows) { &["SystemRoot"] } else { &[] };
    command.env_clear();
    command.envs(
        needed
            .iter()
            .filter_map(|name| Some((name, std::env::var_os(name)?))),
    );
}

/// Ctrl+C in a terminal is for the app, which then lets a running call end.
#[cfg(unix)]
fn keep_apart(command: &mut Command) {
    std::os::unix::process::CommandExt::process_group(command, 0);
}

#[cfg(windows)]
fn keep_apart(command: &mut Command) {
    const NEW_PROCESS_GROUP: u32 = 0x200;
    std::os::windows::process::CommandExt::creation_flags(command, NEW_PROCESS_GROUP);
}
