use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::thread::sleep;
use std::time::{Duration, Instant};

use tempfile::TempDir;

use crate::{Server, answer};

/// As many as the program takes at once.
const MOST: usize = 64;

/// Megabytes. A system holds up to about ten for a caller who does not read.
const MORE_THAN_THE_SYSTEM_HOLDS: usize = 24;

/// How long the program kept `stream` open. It panics after a minute.
fn closed_after(mut stream: TcpStream) -> Duration {
    let started = Instant::now();
    let minute = Some(Duration::from_secs(60));
    stream.set_read_timeout(minute).expect("a timeout");
    let ended = stream.read_to_end(&mut Vec::new());
    let reset = |why: &std::io::Error| why.kind() == ErrorKind::ConnectionReset;
    assert!(ended.as_ref().map_or_else(reset, |_| true), "{ended:?}");
    started.elapsed()
}

fn said(server: &Server, text: &str) -> TcpStream {
    let mut stream = server.connect();
    stream.write_all(text.as_bytes()).expect("sent");
    stream
}

/// The head of a POST that has the key, with a body of `length` still to come.
fn announced(server: &Server, path: &str, kind: &str, length: usize) -> TcpStream {
    let head = format!(
        "POST {path} HTTP/1.1\r\nhost: {}\r\nauthorization: {}\r\nconnection: close\r\n\
         content-type: {kind}\r\ncontent-length: {length}\r\n\r\n",
        server.host(),
        server.bearer()
    );
    said(server, &head)
}

#[test]
fn a_header_that_does_not_end_is_given_up() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    let kept = closed_after(said(&server, "GET / HTTP/1.1\r\n"));
    assert!((9..20).contains(&kept.as_secs()), "{kept:?}");
}

#[test]
fn a_connection_that_asks_nothing_more_is_closed() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    let head = format!("GET / HTTP/1.1\r\nhost: {}\r\n\r\n", server.host());
    let kept = closed_after(said(&server, &head));
    assert!((9..20).contains(&kept.as_secs()), "{kept:?}");
}

#[test]
fn only_so_many_connections_are_taken_and_the_learner_gets_in_after_them() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    let held: Vec<TcpStream> = (0..MOST).map(|_| said(&server, "GET")).collect();
    let started = Instant::now();
    assert_eq!(server.get("/v1/books").status, 200);
    let waited = started.elapsed();
    assert!((8..25).contains(&waited.as_secs()), "{waited:?}");
    drop(held);
}

#[test]
fn a_body_from_which_nothing_arrives_is_given_up() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    let mut stream = announced(&server, "/v1/questions", "application/json", 10);
    stream.write_all(b"{").expect("sent");
    let started = Instant::now();
    assert_eq!(answer(stream).status, 400);
    let waited = started.elapsed();
    assert!((25..45).contains(&waited.as_secs()), "{waited:?}");
}

#[test]
fn a_slow_upload_that_keeps_coming_is_taken_whole() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    let pdf = testkit::pdf::of_pages(&["Water boils"]);
    let mut stream = announced(
        &server,
        "/v1/books?title=Slow",
        "application/pdf",
        pdf.len(),
    );
    for part in pdf.chunks(pdf.len().div_ceil(5)) {
        sleep(Duration::from_secs(8));
        stream.write_all(part).expect("sent");
    }
    assert_eq!(answer(stream).status, 200);
}

#[test]
fn a_refusal_arrives_also_when_the_body_comes_after_it() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    let head = format!(
        "POST /v1/questions HTTP/1.1\r\nhost: {}\r\nconnection: close\r\n\
         content-type: application/json\r\ncontent-length: 40000\r\n\r\n",
        server.host()
    );
    let mut stream = said(&server, &head);
    for _ in 0..4 {
        sleep(Duration::from_millis(100));
        stream.write_all(&[b' '; 10_000]).expect("sent");
    }
    assert_eq!(answer(stream).status, 401);
}

#[test]
fn a_refused_call_is_not_waited_for_long() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    let head = format!(
        "POST /v1/questions HTTP/1.1\r\nhost: {}\r\ncontent-length: 9\r\n\r\n",
        server.host()
    );
    let kept = closed_after(said(&server, &head));
    assert!(kept.as_secs() < 5, "{kept:?}");
}

#[test]
fn callers_who_do_not_read_their_answers_are_given_up() {
    let data = TempDir::new().expect("a folder");
    let server = Server::with_start_page(data.path(), &vec![b'x'; 1 << 20]);
    let ask = format!("GET / HTTP/1.1\r\nhost: {}\r\n\r\n", server.host());
    let ask = ask.repeat(MORE_THAN_THE_SYSTEM_HOLDS);
    let unread: Vec<_> = (0..MOST).map(|_| said(&server, &ask)).collect();
    let mut learner = server.connect();
    let wait = Some(Duration::from_secs(60));
    learner.set_read_timeout(wait).expect("a timeout");
    let head = format!(
        "GET /v1/books HTTP/1.1\r\nhost: {}\r\nauthorization: {}\r\nconnection: close\r\n\r\n",
        server.host(),
        server.bearer()
    );
    learner.write_all(head.as_bytes()).expect("sent");
    assert_eq!(answer(learner).status, 200);
    drop(unread);
}
