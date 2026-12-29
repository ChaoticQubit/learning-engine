use std::time::{Duration, Instant};

use tempfile::TempDir;

use crate::{Answer, Server};

/// Longer than the two reads the server gives a page that loses its document,
/// with room for a busy computer.
const WITHIN_THE_TIME: Duration = Duration::from_secs(120);

/// Pages that all draw what `stream` says, with `more` as the objects from 4.
fn pages(count: usize, more: &[String], stream: usize, resources: &str) -> Vec<u8> {
    let first = 4 + more.len();
    let kids: Vec<String> = (0..count).map(|at| format!("{} 0 R", first + at)).collect();
    let kids = kids.join(" ");
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!("<< /Type /Pages /Kids [{kids}] /Count {count} >>"),
        "<< >>".to_owned(),
    ];
    objects.extend_from_slice(more);
    let page = format!(
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Contents {stream} 0 R \
         /Resources << {resources} >> >>"
    );
    objects.extend(vec![page; count]);
    testkit::pdf::file(&objects, "")
}

fn stream(extra: &str, content: &str) -> String {
    let length = content.len();
    format!("<< {extra} /Length {length} >>\nstream\n{content}\nendstream")
}

fn needs_too_much_memory() -> Vec<u8> {
    let filters = "/Filter [/ASCIIHexDecode /RunLengthDecode /RunLengthDecode /RunLengthDecode]";
    let content = format!("{}0200808080>", "8181".repeat(2100));
    pages(4, &[stream(filters, &content)], 4, "")
}

fn never_ends() -> Vec<u8> {
    let form = "/Type /XObject /Subtype /Form /BBox [0 0 200 200]";
    let objects = [stream(form, "/A Do /A Do"), stream("", "/A Do")];
    pages(1, &objects, 5, "/XObject << /A 4 0 R >>")
}

fn add(server: &Server, title: &str, pdf: &[u8]) -> Answer {
    let path = format!("/v1/books?title={title}");
    server.post(&path, "application/pdf", pdf)
}

fn book(added: &Answer) -> String {
    assert_eq!(
        added.status,
        200,
        "{}",
        String::from_utf8_lossy(&added.body)
    );
    let id = added.json()["book"]["id"].clone();
    format!("/v1/books/{}", id.as_str().expect("an id"))
}

fn in_time(ask: impl FnOnce() -> Answer) -> Answer {
    let started = Instant::now();
    let answer = ask();
    let took = started.elapsed();
    assert!(took < WITHIN_THE_TIME, "{took:?}");
    answer
}

fn assert_a_book_still_works(server: &Server) {
    let pdf = testkit::pdf::of_pages(&["Water boils"]);
    let other = book(&add(server, "Water", &pdf));
    let page = server.get(&format!("{other}/pages/0"));
    assert_eq!(page.json()["text"], "Water boils");
    let picture = server.get(&format!("{other}/pages/0/picture?side=100"));
    assert_eq!(picture.header("content-type"), Some("image/png"));
}

#[test]
fn a_file_that_needs_too_much_memory_is_refused() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    let file = needs_too_much_memory();

    let refused = in_time(|| add(&server, "Large", &file));

    assert_eq!(refused.status, 422);
    assert_eq!(refused.json()["code"], "not-readable");
    assert_eq!(server.get("/v1/books").json(), serde_json::json!([]));
    assert_a_book_still_works(&server);
}

#[test]
fn a_page_that_never_ends_is_an_error_within_its_limit() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    let added = in_time(|| add(&server, "Endless", &never_ends()));
    let endless = book(&added);
    assert_eq!(added.json()["pages_unread"], 1);

    let picture = in_time(|| server.get(&format!("{endless}/pages/0/picture?side=100")));
    assert_eq!(picture.status, 422);
    assert_eq!(picture.json()["code"], "not-readable");
    assert_a_book_still_works(&server);
}
