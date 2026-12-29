use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

/// What the server does with a request.
#[derive(Clone)]
pub(crate) enum Answer {
    Reply {
        status: u16,
        headers: Vec<(&'static str, String)>,
        body: String,
    },
    /// `start` and then `pad` spaces. Without `ends` no length is named and the
    /// connection stays open.
    Long {
        status: u16,
        headers: Vec<(&'static str, String)>,
        start: Vec<u8>,
        pad: usize,
        ends: bool,
    },
    /// Reads the request and never answers.
    Silence,
}

impl Answer {
    pub(crate) fn json(status: u16, body: &Value) -> Self {
        Self::Reply {
            status,
            headers: Vec::new(),
            body: body.to_string(),
        }
    }
}

/// One request as it arrived. It has no `Debug`, so that no failing test can
/// print a header.
#[derive(Clone)]
pub(crate) struct Request {
    pub(crate) path: String,
    pub(crate) headers: Vec<(String, String)>,
    pub(crate) body: String,
}

impl Request {
    pub(crate) fn header(&self, name: &str) -> Option<&str> {
        let found = self.headers.iter().find(|(key, _)| key == name);
        found.map(|(_, value)| value.as_str())
    }

    pub(crate) fn holds(&self, text: &str) -> bool {
        let in_headers = self.headers.iter().any(|(_, value)| value.contains(text));
        in_headers || self.body.contains(text) || self.path.contains(text)
    }
}

/// A server on 127.0.0.1 that gives every request the same answer. It lives as
/// long as the test process.
pub(crate) struct Server {
    pub(crate) url: String,
    seen: Arc<Mutex<Vec<Request>>>,
    wrote: Receiver<usize>,
}

impl Server {
    pub(crate) fn start(answer: Answer) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let url = format!("http://{}", listener.local_addr().expect("an address"));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&seen);
        let (tell, wrote) = channel();
        thread::spawn(move || {
            let mut held = Vec::new();
            for stream in listener.incoming().flatten() {
                held.extend(serve(stream, &answer, &log, &tell));
            }
        });
        Self { url, seen, wrote }
    }

    pub(crate) fn requests(&self) -> Vec<Request> {
        self.seen.lock().expect("the log").clone()
    }

    /// The bytes of a long body that went out before the other side hung up.
    /// It yields while it waits, so that the client can close its connection.
    pub(crate) async fn wrote(&self) -> usize {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            if let Ok(wrote) = self.wrote.try_recv() {
                return wrote;
            }
            assert!(Instant::now() < deadline, "a long body");
            tokio::task::yield_now().await;
        }
    }
}

/// Returns the connection when it has to stay open.
fn serve(
    stream: TcpStream,
    answer: &Answer,
    log: &Mutex<Vec<Request>>,
    tell: &Sender<usize>,
) -> Option<TcpStream> {
    let mut reader = BufReader::new(stream);
    let request = read_request(&mut reader)?;
    log.lock().expect("the log").push(request);
    let mut stream = reader.into_inner();
    match answer {
        Answer::Silence => Some(stream),
        Answer::Reply {
            status,
            headers,
            body,
        } => {
            let head = head(*status, headers, Some(body.len()));
            let reply = format!("{head}{body}");
            stream.write_all(reply.as_bytes()).expect("the reply");
            None
        }
        Answer::Long {
            status,
            headers,
            start,
            pad,
            ends,
        } => {
            let length = ends.then(|| start.len() + pad);
            let head = head(*status, headers, length);
            let wrote = pour(&mut stream, head.as_bytes(), start, *pad);
            let _nobody_asks = tell.send(wrote);
            (!ends).then_some(stream)
        }
    }
}

fn head(status: u16, headers: &[(&str, String)], length: Option<usize>) -> String {
    let extra: String = headers
        .iter()
        .map(|(name, value)| format!("{name}: {value}\r\n"))
        .collect();
    let length = length.map_or_else(String::new, |length| {
        format!("content-length: {length}\r\n")
    });
    format!(
        "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\nconnection: close\r\n\
         {extra}{length}\r\n"
    )
}

/// Writes until all is out or the other side hangs up.
fn pour(stream: &mut TcpStream, head: &[u8], start: &[u8], pad: usize) -> usize {
    let spaces = [b' '; 65536];
    let mut wrote = 0;
    let whole = stream
        .write_all(head)
        .and_then(|()| stream.write_all(start));
    while whole.is_ok() && wrote < pad {
        let part = &spaces[..spaces.len().min(pad - wrote)];
        if stream.write_all(part).is_err() {
            break;
        }
        wrote += part.len();
    }
    wrote
}

fn read_request(reader: &mut BufReader<TcpStream>) -> Option<Request> {
    let first = read_line(reader)?;
    let path = first.split(' ').nth(1)?.to_string();
    let mut headers = Vec::new();
    loop {
        let line = read_line(reader)?;
        let Some((name, value)) = line.split_once(": ") else {
            break;
        };
        headers.push((name.to_lowercase(), value.to_string()));
    }
    let mut request = Request {
        path,
        headers,
        body: String::new(),
    };
    let length = request.header("content-length");
    let mut body = vec![0; length.and_then(|text| text.parse().ok()).unwrap_or(0)];
    reader.read_exact(&mut body).ok()?;
    request.body = String::from_utf8(body).ok()?;
    Some(request)
}

fn read_line(reader: &mut BufReader<TcpStream>) -> Option<String> {
    let mut line = String::new();
    if reader.read_line(&mut line).ok()? == 0 {
        return None;
    }
    Some(line.trim_end().to_string())
}
