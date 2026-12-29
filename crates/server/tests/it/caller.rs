use tempfile::TempDir;

use crate::{Answer, Server, key_in};

const BOOK: &str = "/v1/books/00000000-0000-0000-0000-000000000009";
const ONE: &str = "/v1/questions/00000000-0000-0000-0000-000000000009";

fn every_call() -> Vec<(String, &'static str)> {
    let get = [
        "/v1/books".to_owned(),
        BOOK.to_owned(),
        format!("{BOOK}/pages/0"),
        format!("{BOOK}/pages/0/picture?side=100"),
        format!("{BOOK}/questions"),
        format!("{BOOK}/score"),
        "/v1/study/cards?limit=5".to_owned(),
        "/v1/model".to_owned(),
    ];
    let json = [
        format!("{BOOK}/pages/0/quote"),
        format!("{BOOK}/drafts"),
        "/v1/questions".to_owned(),
        format!("{ONE}/accept"),
        format!("{ONE}/reject"),
        format!("{ONE}/restore"),
        format!("{ONE}/replace"),
        "/v1/study/answers".to_owned(),
        "/v1/study/judgements".to_owned(),
    ];
    let mut all: Vec<(String, &str)> = get.map(|path| (format!("GET {path}"), "")).into();
    all.extend(json.map(|path| (format!("POST {path}"), "application/json")));
    all.push(("POST /v1/books?title=A".to_owned(), "application/pdf"));
    all
}

#[test]
fn a_call_without_a_key_is_refused() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    for (line, kind) in every_call() {
        let answer = with(&server, &line, ("content-type", kind));
        assert_eq!(answer.status, 401, "{line}");
        assert_eq!(answer.json()["code"], "not-allowed", "{line}");
    }
}

fn with(server: &Server, line: &str, header: (&str, &str)) -> Answer {
    let host = server.host();
    server.send(line, &[("host", host.as_str()), header], b"{}")
}

fn saying(server: &Server, line: &str, key: &str) -> Answer {
    with(server, line, ("authorization", key))
}

#[test]
fn a_call_with_a_wrong_key_is_refused() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    let key = server.key.clone();
    let wrong = [
        String::new(),
        "Bearer ".to_owned(),
        key.clone(),
        format!("Basic {key}"),
        format!("Bearer {}", "0".repeat(64)),
        format!("Bearer {}", &key[..63]),
        format!("Bearer {key}0"),
        format!("Bearer {}", key.to_uppercase()),
    ];
    for said in wrong {
        let answer = saying(&server, "GET /v1/books", &said);
        assert_eq!(answer.status, 401, "{said:?}");
    }
    let right = saying(&server, "GET /v1/books", &server.bearer());
    assert_eq!(right.status, 200);
}

#[test]
fn a_key_of_an_earlier_start_is_refused() {
    let data = TempDir::new().expect("a folder");
    let first = Server::start(data.path());
    let earlier = first.bearer();
    first.stop();
    let server = Server::start(data.path());
    assert_ne!(server.bearer(), earlier);
    assert_eq!(server.key.len(), 64);
    for (line, _) in every_call() {
        assert_eq!(saying(&server, &line, &earlier).status, 401, "{line}");
    }
}

#[test]
fn the_files_of_the_screens_need_no_key() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    assert_ne!(saying(&server, "GET /", "").status, 401);
}

#[cfg(unix)]
#[test]
fn the_page_with_the_key_is_for_its_owner_and_goes_at_the_end() {
    use std::os::unix::fs::PermissionsExt;

    let data = TempDir::new().expect("a folder");
    let page = data.path().join("open.html");
    std::fs::write(&page, "left by a program that was killed").expect("a file");
    let mut server = Server::start(data.path());
    let rights = page.metadata().expect("the page").permissions();
    assert_eq!(rights.mode() & 0o777, 0o600);
    assert_eq!(key_in(data.path()), server.key);
    server.interrupt();
    assert!(server.ended().success());
    assert!(!page.exists());
}
