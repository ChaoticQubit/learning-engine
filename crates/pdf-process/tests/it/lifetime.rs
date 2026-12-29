use std::io::{Error, ErrorKind, Read};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use gateway_pdf::{PdfDocument, PdfError, PdfReader};

use crate::{LONG, SHORT, child, open, reader, started_with, text};

/// Where a PDF process says that it lives, by connecting and staying.
struct Watch {
    listener: TcpListener,
    address: String,
}

impl Watch {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
        listener.set_nonblocking(true).expect("set");
        let address = listener.local_addr().expect("an address").to_string();
        Self { listener, address }
    }

    fn connected(&self) -> TcpStream {
        let end = Instant::now() + LONG;
        loop {
            if let Ok((stream, _)) = self.listener.accept() {
                stream.set_nonblocking(false).expect("set");
                stream.set_read_timeout(Some(LONG)).expect("set");
                return stream;
            }
            assert!(Instant::now() < end, "the process did not connect");
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn file(&self) -> Arc<[u8]> {
        self.address.as_bytes().into()
    }
}

/// Waits for the end of the process behind `stream`. Windows resets the
/// connection of a process that was ended.
fn assert_ends(mut stream: TcpStream) {
    let read = stream.read_to_end(&mut Vec::new());
    let reset = |why: &Error| why.kind() == ErrorKind::ConnectionReset;
    let ended = read.as_ref().err().is_none_or(reset);
    assert!(ended, "the process lives on: {read:?}");
}

fn opened(watch: &Watch) -> (Box<dyn PdfDocument>, TcpStream) {
    let document = reader().open(watch.file()).expect("a document");
    let stream = watch.connected();
    (document, stream)
}

#[test]
fn a_dropped_document_takes_its_process_with_it() {
    let watch = Watch::new();
    let (document, stream) = opened(&watch);

    drop(document);
    assert_ends(stream);
}

#[test]
fn a_process_that_ignores_the_end_of_its_input_ends_with_the_document() {
    let watch = Watch::new();
    let (document, stream) = opened(&watch);
    assert!(text(document.as_ref(), 7).is_ok());

    drop(document);
    assert_ends(stream);
}

#[test]
fn a_call_past_its_time_ends_the_process() {
    let watch = Watch::new();
    let reader = started_with("serve", LONG, SHORT);
    let document = reader.open(watch.file()).expect("a document");
    let stream = watch.connected();

    assert_eq!(text(document.as_ref(), 1), Err(PdfError::Lost));
    assert_ends(stream);
}

fn app(watch: &Watch, page: Option<&str>) -> (Child, TcpStream) {
    let mut command = Command::new(child());
    command.args(["app", &watch.address]).args(page);
    let app = command.spawn().expect("the app starts");
    let stream = watch.connected();
    (app, stream)
}

fn killed(mut app: Child) {
    app.kill().expect("killed");
    app.wait().expect("ended");
}

#[test]
fn a_killed_app_takes_an_idle_process_with_it() {
    let watch = Watch::new();
    let (app, stream) = app(&watch, None);

    killed(app);
    assert_ends(stream);
}

#[test]
fn a_killed_app_takes_a_process_in_the_middle_of_a_page_with_it() {
    let watch = Watch::new();
    let (app, stream) = app(&watch, Some("1"));
    thread::sleep(Duration::from_millis(500));

    killed(app);
    assert_ends(stream);
}

#[test]
fn a_process_starts_without_the_variables_of_the_app() {
    assert!(std::env::vars_os().next().is_some(), "nothing to inherit");

    let started = open(&started_with("alone", LONG, LONG), "a");

    assert_eq!(started.err(), None);
}
