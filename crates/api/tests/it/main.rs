mod books;
mod draft_lines;
mod drafts;
mod mark_questions;
mod refusals;
mod rounds;
mod sections;
mod site;
mod study;
mod videos;
mod videos_state;
mod waiting;

use api::{Access, Refused, RequestParts, Router, router};
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Request, StatusCode, header, request};
use contract::{AddedBook, Scope};
use engine::Engine;
use serde_json::Value;
use tempfile::TempDir;
use testkit::samples::scope;
use tower::ServiceExt;

/// Takes the learner from a header, as a test needs more than one.
struct ByHeader;

impl Access for ByHeader {
    fn scope(&self, request: &RequestParts) -> Result<Scope, Refused> {
        let learner = request.headers.get("x-learner").ok_or(Refused)?;
        let learner = learner.to_str().map_err(|_| Refused)?;
        Ok(scope(learner.parse().map_err(|_| Refused)?))
    }
}

struct App {
    _dir: TempDir,
    router: Router,
}

struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("a JSON body")
    }
}

impl App {
    fn new() -> Self {
        Self::on(|engine| router(engine, ByHeader))
    }

    /// An app on a new database, with the routes that `serve` makes of it.
    fn on(serve: impl FnOnce(Engine) -> Router) -> Self {
        let dir = TempDir::new().expect("a folder");
        let engine = Engine::open(&dir.path().join("db")).expect("a database");
        Self {
            _dir: dir,
            router: serve(engine),
        }
    }

    async fn send(&self, request: Request<Body>) -> Answer {
        let response = self.router.clone().oneshot(request).await.expect("served");
        let (parts, body) = response.into_parts();
        let body = to_bytes(body, usize::MAX).await.expect("a whole body");
        Answer {
            status: parts.status,
            headers: parts.headers,
            body: body.to_vec(),
        }
    }

    async fn get(&self, path: &str) -> Answer {
        self.send(sent(Request::get(path), Body::empty())).await
    }

    async fn post(&self, path: &str, kind: &str, body: impl Into<Body>) -> Answer {
        let request = Request::post(path).header(header::CONTENT_TYPE, kind);
        self.send(sent(request, body.into())).await
    }

    async fn add_book(&self, title: &str, line: &str) -> AddedBook {
        let path = format!("/v1/books?title={title}");
        let pdf = testkit::pdf::of_pages(&[line]);
        let answer = self.post(&path, "application/pdf", pdf).await;
        assert_eq!(answer.status, StatusCode::OK);
        serde_json::from_slice(&answer.body).expect("an added book")
    }
}

/// An app with one book, and the path of that book.
async fn app_with_book() -> (App, String) {
    let app = App::new();
    let added = app.add_book("t", "a").await;
    let book = format!("/v1/books/{}", added.book.id.uuid());
    (app, book)
}

/// The request of learner 1.
fn sent(request: request::Builder, body: Body) -> Request<Body> {
    let request = request.header("x-learner", "1");
    request.body(body).expect("a request")
}
