use contract::{AnswerId, QuestionId};
use serde_json::json;
use tempfile::TempDir;
use testkit::samples::id;

use crate::Server;

const JSON: &str = "application/json";

/// Adds a book and a question about it, and gives the path of the book.
fn book_with_question(server: &Server) -> String {
    let pdf = testkit::pdf::of_pages(&["Paris is in France"]);
    let added = server.post("/v1/books?title=France", "application/pdf", &pdf);
    assert_eq!(added.status, 200);
    let book = added.json()["book"]["id"].clone();
    let question: QuestionId = id(5);
    let new = format!(
        r#"{{"id":"{}","book":{book},"quotes":[],"content":{}}}"#,
        question.uuid(),
        r#"{"format":"typed","prompt":"capital of France","accepted":["Paris"],"wrong":[]}"#
    );
    let made = server.post("/v1/questions", JSON, new.as_bytes());
    assert_eq!(made.status, 200);
    format!("/v1/books/{}", book.as_str().expect("an id"))
}

#[test]
fn what_a_learner_does_is_there_after_a_restart() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    let book = book_with_question(&server);
    let answer: AnswerId = id(6);
    let question: QuestionId = id(5);
    let reply = json!({
        "id": answer, "question": question, "text": "Paris", "help": "none", "taken_ms": 9,
    });
    let reply = reply.to_string();
    let first = server.post("/v1/study/answers", JSON, reply.as_bytes());
    assert_eq!(first.json()["grade"], "good");
    server.stop();

    let server = Server::start(data.path());
    assert_eq!(server.get("/v1/books").json()[0]["title"], "France");
    let listed = server.get(&format!("{book}/questions")).json();
    assert_eq!(listed["cards"][0]["state"], "active");
    let again = server.post("/v1/study/answers", JSON, reply.as_bytes());
    assert_eq!(again.json(), first.json());
    let due = server.get("/v1/study/cards?limit=5").json();
    assert_eq!(due["cards"], json!([]));
    let picture = server.get(&format!("{book}/pages/0/picture?side=100"));
    assert_eq!(picture.header("content-type"), Some("image/png"));
}

#[test]
fn another_website_cannot_reach_the_program() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    let host = server.host();
    let local = format!("localhost:{}", server.port);
    let own = format!("http://{local}");
    let key = server.bearer();
    let headers = [
        ("host", local.as_str()),
        ("origin", own.as_str()),
        ("authorization", &key),
    ];
    assert_eq!(server.send("GET /v1/books", &headers, b"").status, 200);
    let refused = [
        ("host", "evil.example"),
        ("origin", "http://evil.example"),
        ("sec-fetch-site", "cross-site"),
    ];
    for (name, value) in refused {
        let mut headers = vec![(name, value)];
        if name != "host" {
            headers.push(("host", &host));
        }
        let answer = server.send("GET /v1/books", &headers, b"");
        assert_eq!(answer.status, 403, "{name}");
    }
    let form = "application/x-www-form-urlencoded";
    let posted = server.post("/v1/questions", form, b"id=1");
    assert_eq!(posted.status, 415);
    for answer in [server.get("/v1/books"), server.get("/"), posted] {
        let policy = answer.header("content-security-policy");
        assert!(policy.is_some_and(|policy| policy.contains("default-src 'self'")));
        assert_eq!(answer.header("x-content-type-options"), Some("nosniff"));
        assert_eq!(answer.header("referrer-policy"), Some("no-referrer"));
        let resource = answer.header("cross-origin-resource-policy");
        assert_eq!(resource, Some("same-origin"));
        assert_eq!(answer.header("access-control-allow-origin"), None);
    }
}

#[test]
fn the_screens_of_a_folder_are_served() {
    let data = TempDir::new().expect("a folder");
    let server = Server::with_start_page(data.path(), b"<p>home</p>");
    assert_eq!(server.get("/").body, b"<p>home</p>");
}

#[test]
fn videos_are_there_only_when_they_are_switched_on() {
    let data = TempDir::new().expect("a folder");
    let server = Server::start(data.path());
    let videos = format!("{}/videos", book_with_question(&server));
    assert_eq!(server.get(&videos).status, 404);
    let questions = videos.replace("/videos", "/marks/questions");
    assert_eq!(server.get(&questions).status, 404);
    drop(server);
    let mut command = crate::program();
    command.arg("--data").arg(data.path()).arg("--videos");
    let server = Server::of(command, data.path());
    let listed = server.get(&videos);
    assert_eq!((listed.status, listed.json()), (200, json!([])));
    assert_eq!(server.get(&questions).json()["state"], "idle");
    let refused = server.post(&questions, JSON, b"");
    assert_eq!(refused.json()["code"], "no-model");
}
