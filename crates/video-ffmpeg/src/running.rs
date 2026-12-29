use std::io::{self, Read};
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::thread;
use std::time::{Duration, Instant};

use gateway_video::VideoError;

/// A program that was started, whose output is read in parts of one size. It is
/// ended when this is dropped.
pub(crate) struct Running {
    child: Child,
    parts: Receiver<io::Result<Vec<u8>>>,
    wait: Duration,
}

impl Running {
    pub(crate) fn start(
        mut command: Command,
        size: usize,
        wait: Duration,
    ) -> Result<Self, VideoError> {
        if !Path::new(command.get_program()).is_absolute() {
            return Err(VideoError::NoProgram);
        }
        pass_on_only_what_it_needs(&mut command);
        command.stdin(Stdio::null()).stderr(Stdio::null());
        let child = command.stdout(Stdio::piped()).spawn();
        let mut child = child.map_err(|why| not_started(&why))?;
        let (sender, parts) = sync_channel(0);
        let output = child.stdout.take();
        let running = Self { child, parts, wait };
        let output = output.ok_or(VideoError::Failed)?;
        let reader = thread::Builder::new().spawn(move || pass_on(output, size, &sender));
        reader.map_err(|_| VideoError::Failed)?;
        Ok(running)
    }

    /// The next part, the last of which may be shorter. `None` is the end.
    pub(crate) fn next(&mut self) -> Result<Option<Vec<u8>>, VideoError> {
        match self.parts.recv_timeout(self.wait) {
            Ok(part) => part.map(Some).map_err(|_| VideoError::Failed),
            Err(RecvTimeoutError::Disconnected) => Ok(None),
            Err(RecvTimeoutError::Timeout) => Err(VideoError::TooSlow),
        }
    }

    /// Whether the program ended well, after its output did.
    pub(crate) fn succeeded(&mut self) -> Result<bool, VideoError> {
        let end = Instant::now() + self.wait;
        while Instant::now() < end {
            match self.child.try_wait() {
                Ok(Some(status)) => return Ok(status.success()),
                Ok(None) => thread::sleep(Duration::from_millis(2)),
                Err(_) => return Err(VideoError::Failed),
            }
        }
        Err(VideoError::TooSlow)
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        drop(self.child.kill());
        drop(self.child.wait());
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
