use std::io::{self, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use gate::ReadError;
use wire::{Line, MAX_LINE, PROTOCOL, Reply, Request, Response, read_line};

const TAIL: usize = 4 * 1024;
const POLL: Duration = Duration::from_millis(5);

/// How the program ended when the app stopped it.
#[derive(Debug, PartialEq, Eq)]
pub enum Stopped {
    NotRunning,
    Exited,
    Killed,
}

/// One started program and the threads that keep its pipes from filling up.
/// Dropping it kills the program.
pub(crate) struct Running {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<io::Result<Line>>,
    errors: Arc<Mutex<Vec<u8>>>,
    next_id: u64,
}

impl Running {
    pub(crate) fn start(program: &Path) -> io::Result<Self> {
        let mut child = spawn(program)?;
        let (input, output, error) = (child.stdin.take(), child.stdout.take(), child.stderr.take());
        let errors = Arc::default();
        let (send, lines) = sync_channel(1);
        let running = Self {
            child,
            input,
            lines,
            errors,
            next_id: 0,
        };
        let (Some(output), Some(error)) = (output, error) else {
            return Err(io::Error::other("the program has no pipes"));
        };
        keep_lines(output, send);
        keep_tail(error, Arc::clone(&running.errors));
        Ok(running)
    }

    pub(crate) fn id(&self) -> u32 {
        self.child.id()
    }

    /// Sends one request and waits at most `limit` for its response.
    pub(crate) fn ask(&mut self, path: &str, limit: Duration) -> Result<Reply, ReadError> {
        self.next_id += 1;
        let request = Request {
            version: PROTOCOL,
            id: self.next_id,
            path: path.to_owned(),
        };
        self.send(&request)
            .map_err(|why| ReadError::Crashed(why.to_string()))?;
        match self.lines.recv_timeout(limit) {
            Ok(Ok(Line::Full(line))) => self.understand(&line),
            Ok(Ok(Line::TooLong)) => Err(ReadError::TooLong),
            Err(RecvTimeoutError::Timeout) => Err(ReadError::TimedOut),
            _ => Err(ReadError::Crashed(self.tail())),
        }
    }

    fn send(&mut self, request: &Request) -> io::Result<()> {
        let mut line = serde_json::to_vec(request)?;
        line.push(b'\n');
        let input = self.input.as_mut().ok_or(io::ErrorKind::BrokenPipe)?;
        input.write_all(&line)?;
        input.flush()
    }

    fn understand(&self, line: &[u8]) -> Result<Reply, ReadError> {
        let response: Response =
            serde_json::from_slice(line).map_err(|why| ReadError::Garbled(why.to_string()))?;
        if (response.version, response.id) != (PROTOCOL, self.next_id) {
            return Err(ReadError::Garbled(format!(
                "version {}, id {}",
                response.version, response.id
            )));
        }
        Ok(response.reply)
    }

    fn tail(&self) -> String {
        let errors = self.errors.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&errors).into_owned()
    }

    /// Closes the input of the program, waits up to `wait`, then kills it.
    pub(crate) fn stop(mut self, wait: Duration) -> io::Result<Stopped> {
        drop(self.input.take());
        let end = Instant::now() + wait;
        while Instant::now() < end {
            if self.child.try_wait()?.is_some() {
                return Ok(Stopped::Exited);
            }
            thread::sleep(POLL);
        }
        self.child.kill()?;
        self.child.wait()?;
        Ok(Stopped::Killed)
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Err(why) = self.child.kill().and_then(|()| self.child.wait()) {
            eprintln!("the program {} could not be ended: {why}", self.child.id());
        }
    }
}

/// Retries while Linux calls a just written program busy, which happens when
/// another thread started a process while the file was still open.
fn spawn(program: &Path) -> io::Result<Child> {
    let mut command = Command::new(program);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let end = Instant::now() + Duration::from_secs(1);
    loop {
        match command.spawn() {
            Err(why) if why.kind() == io::ErrorKind::ExecutableFileBusy && Instant::now() < end => {
                thread::sleep(POLL);
            }
            started => return started,
        }
    }
}

/// Hands on one line at a time and stops after the first that is not whole.
fn keep_lines(output: ChildStdout, to: SyncSender<io::Result<Line>>) {
    thread::spawn(move || {
        let mut output = BufReader::new(output);
        loop {
            let line = read_line(&mut output, MAX_LINE);
            let more = matches!(line, Ok(Line::Full(_)));
            if to.send(line).is_err() || !more {
                break;
            }
        }
    });
}

fn keep_tail(mut from: impl Read + Send + 'static, into: Arc<Mutex<Vec<u8>>>) {
    thread::spawn(move || {
        let mut block = [0; TAIL];
        while let Ok(read @ 1..) = from.read(&mut block) {
            let mut tail = into.lock().unwrap_or_else(PoisonError::into_inner);
            tail.extend_from_slice(&block[..read]);
            let extra = tail.len().saturating_sub(TAIL);
            tail.drain(..extra);
        }
    });
}
