use std::io::{self, Read};
use std::path::Path;
use std::process::{ChildStdout, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use gateway_video::VideoError;

use crate::Limits;
use crate::memory::{self, Program, Verdict, lock};

/// A program that was started, whose output is read in parts of one size. It is
/// ended when it takes too long or too much memory, and when this is dropped.
pub(crate) struct Running {
    program: Program,
    parts: Receiver<io::Result<Vec<u8>>>,
    wait: Duration,
    verdict: Verdict,
}

impl Running {
    pub(crate) fn start(
        mut command: Command,
        size: usize,
        limits: Limits,
    ) -> Result<Self, VideoError> {
        if !Path::new(command.get_program()).is_absolute() {
            return Err(VideoError::NoProgram);
        }
        pass_on_only_what_it_needs(&mut command);
        command.stdin(Stdio::null()).stderr(Stdio::null());
        let child = command.stdout(Stdio::piped()).spawn();
        let mut child = child.map_err(|why| not_started(&why))?;
        let output = child.stdout.take();
        let program = Arc::new(Mutex::new(child));
        let verdict = memory::watch(&program, limits.memory);
        let verdict = verdict.inspect_err(|_| memory::end(&program))?;
        let (sender, parts) = sync_channel(0);
        let running = Self {
            program,
            parts,
            wait: limits.wait,
            verdict,
        };
        let output = output.ok_or(VideoError::Failed)?;
        let reader = thread::Builder::new().spawn(move || pass_on(output, size, &sender));
        reader.map_err(|_| VideoError::Failed)?;
        Ok(running)
    }

    /// The next part, the last of which may be shorter. `None` is the end.
    pub(crate) fn next(&mut self) -> Result<Option<Vec<u8>>, VideoError> {
        let part = self.parts.recv_timeout(self.wait);
        self.allowed()?;
        match part {
            Ok(part) => part.map(Some).map_err(|_| VideoError::Failed),
            Err(RecvTimeoutError::Disconnected) => Ok(None),
            Err(RecvTimeoutError::Timeout) => Err(VideoError::TooSlow),
        }
    }

    /// Whether the program ended well, after its output did.
    pub(crate) fn succeeded(&mut self) -> Result<bool, VideoError> {
        let end = Instant::now() + self.wait;
        while Instant::now() < end {
            let status = lock(&self.program).try_wait();
            self.allowed()?;
            match status {
                Ok(Some(status)) => return Ok(status.success()),
                Ok(None) => thread::sleep(Duration::from_millis(2)),
                Err(_) => return Err(VideoError::Failed),
            }
        }
        Err(VideoError::TooSlow)
    }

    fn allowed(&self) -> Result<(), VideoError> {
        self.verdict.get().map_or(Ok(()), |&why| Err(why))
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        memory::end(&self.program);
    }
}

fn pass_on(mut output: ChildStdout, size: usize, to: &SyncSender<io::Result<Vec<u8>>>) {
    loop {
        let mut part = Vec::with_capacity(size);
        let read = output.by_ref().take(size as u64).read_to_end(&mut part);
        let last = part.len() < size;
        let part = match read {
            Ok(0) => return,
            Ok(_) => Ok(part),
            Err(why) => Err(why),
        };
        if to.send(part).is_err() || last {
            return;
        }
    }
}

fn not_started(why: &io::Error) -> VideoError {
    match why.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied => VideoError::NoProgram,
        _ => VideoError::Failed,
    }
}

fn pass_on_only_what_it_needs(command: &mut Command) {
    command.env_clear();
    let root = std::env::var_os("SystemRoot").filter(|_| cfg!(windows));
    command.envs(root.map(|value| ("SystemRoot", value)));
}
