mod app;
mod caller;
mod connections;
mod limits;
#[cfg(unix)]
mod opening;
mod program;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const PATIENCE: Duration = Duration::from_secs(150);

/// The real program on a free port. It is killed when this is dropped.
struct Server {
    child: Child,
    port: u16,
    key: String,
}

struct Answer {
    status: u16,
    head: String,
    body: Vec<u8>,
}

impl Answer {
    fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).expect("a JSON body")
    }

    fn header(&self, name: &str) -> Option<&str> {
        let lines = self.head.lines().filter_map(|line| line.split_once(": "));
        let mut lines = lines.filter(|(found, _)| found.eq_ignore_ascii_case(name));
        lines.next().map(|(_, value)| value)
    }
}

fn program() -> Command {
    Command::new(env!("CARGO_BIN_EXE_server"))
}

impl Server {
    fn start(data: &Path) -> Self {
        let mut command = program();
        command.arg("--data").arg(data);
        Self::of(command, data)
    }

    /// Starts with a folder of screens that holds only this start page.
    fn with_start_page(data: &Path, page: &[u8]) -> Self {
        let screens = data.join("screens");
        std::fs::create_dir(&screens).expect("a folder");
        std::fs::write(screens.join("index.html"), page).expect("a file");
        let mut command = program();
        command.arg("--data").arg(data);
        command.arg("--screens").arg(screens);
        Self::of(command, data)
    }

    /// Runs `command` on a free port and waits for the line that says where.
    /// The key is read where the program leaves it, in its `data` folder.
    fn of(mut command: Command, data: &Path) -> Self {
        command.args(["--port", "0"]).stdout(Stdio::piped());
        let mut child = command.spawn().expect("the program starts");
        let out = child.stdout.take().expect("a pipe");
        let mut line = String::new();
        BufReader::new(out).read_line(&mut line).expect("a line");
        let port = line.trim().strip_prefix("ready on http://127.0.0.1:");
        let port = port.and_then(|port| port.parse().ok());
        let mut server = Self {
            child,
            port: 0,
            key: String::new(),
        };
        server.port = port.unwrap_or_else(|| panic!("no address in {line:?}"));
        server.key = key_in(data);
        server
    }

    fn bearer(&self) -> String {
        format!("Bearer {}", self.key)
    }

    fn host(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }

    fn connect(&self) -> TcpStream {
        let stream = TcpStream::connect(("127.0.0.1", self.port)).expect("it listens");
        stream.set_read_timeout(Some(PATIENCE)).expect("a timeout");
        stream
    }

    /// One request with exactly these headers, beside the length.
    fn send(&self, line: &str, headers: &[(&str, &str)], body: &[u8]) -> Answer {
        let mut head = format!("{line} HTTP/1.1\r\nconnection: close\r\n");
        for (name, value) in headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        head.push_str(&format!("content-length: {}\r\n\r\n", body.len()));
        let mut stream = self.connect();
        stream.write_all(head.as_bytes()).expect("sent");
        stream.write_all(body).expect("sent");
        answer(stream)
    }

    fn get(&self, path: &str) -> Answer {
        let (host, key) = (self.host(), self.bearer());
        let headers = [("host", host.as_str()), ("authorization", &key)];
        self.send(&format!("GET {path}"), &headers, b"")
    }

    fn post(&self, path: &str, kind: &str, body: &[u8]) -> Answer {
        let (host, key) = (self.host(), self.bearer());
        let headers = [
            ("host", host.as_str()),
            ("content-type", kind),
            ("authorization", &key),
        ];
        self.send(&format!("POST {path}"), &headers, body)
    }

    /// Tells the program to stop, as Ctrl+C does.
    #[cfg(unix)]
    fn interrupt(&self) {
        let id = self.child.id().to_string();
        let sent = Command::new("kill").args(["-INT", &id]).status();
        assert!(sent.expect("kill runs").success());
    }

    fn ended(&mut self) -> ExitStatus {
        let started = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait().expect("a child") {
                return status;
            }
            assert!(started.elapsed() < PATIENCE, "the program does not stop");
            sleep(Duration::from_millis(20));
        }
    }

    fn stop(mut self) {
        self.child.kill().expect("killed");
        self.ended();
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        _ = self.child.kill();
        _ = self.child.wait();
    }
}

/// The key in the page that leads the learner to the program.
fn key_in(data: &Path) -> String {
    let page = std::fs::read_to_string(data.join("open.html")).expect("the page");
    let after = page.split_once("#key=").expect("a key").1;
    after
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect()
}

fn answer(mut stream: TcpStream) -> Answer {
    let mut all = Vec::new();
    stream.read_to_end(&mut all).expect("an answer");
    let end = all.windows(4).position(|four| four == b"\r\n\r\n");
    let end = end.expect("a head");
    let head = String::from_utf8_lossy(&all[..end]).into_owned();
    let status = head.split(' ').nth(1).and_then(|code| code.parse().ok());
    Answer {
        status: status.expect("a status"),
        head,
        body: all[end + 4..].to_vec(),
    }
}
