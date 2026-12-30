use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use contract::DraftLine;
use engine::{Completion, Engine, Model, ModelError, Prompt};
use serde_json::{Value, json};
use tempfile::TempDir;
use testkit::samples::scope;
use testkit::{ScriptedModel, agreeing};
use tokio::net::TcpListener;
use tokio::task::block_in_place;
use tokio::time::sleep;

use crate::ByHeader;
use crate::draft_lines::{LINES, one, wish_for_two};
use crate::drafts::LINE;

/// Longer than the app waits for a caller who takes nothing.
const THINKING: Duration = Duration::from_secs(35);

/// Thinks long before it writes the second time.
struct Slow(Arc<ScriptedModel>);

#[async_trait]
impl Model for Slow {
    async fn complete(&self, prompt: &Prompt) -> Result<Completion, ModelError> {
        let writes = agreeing(prompt, &[]).is_none();
        if writes && self.0.writes().len() == 1 {
            sleep(THINKING).await;
        }
        self.0.complete(prompt).await
    }
}

struct Served {
    _dir: TempDir,
    port: u16,
    path: String,
}

/// The app on a port of this machine, with one book, asking `model`.
async fn served(model: Arc<dyn Model>) -> Served {
    let dir = TempDir::new().expect("a folder");
    let engine = Engine::open(&dir.path().join("db")).expect("a database");
    let pdf = testkit::pdf::of_pages(&[LINE]);
    let added = engine.books().add(&scope(1), "t".into(), pdf.into()).await;
    let book = added.expect("a book").book.id.uuid();
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let port = listener.local_addr().expect("an address").port();
    let engine = engine.with_model(model);
    let stop = std::future::pending();
    tokio::spawn(api::serve(listener, engine, ByHeader, None, stop));
    Served {
        _dir: dir,
        port,
        path: format!("/v1/books/{book}/drafts"),
    }
}

/// A caller of the app who has sent a wish for two questions.
fn calling(served: &Served) -> BufReader<TcpStream> {
    let mut stream = TcpStream::connect(("127.0.0.1", served.port)).expect("it listens");
    let patience = Some(Duration::from_secs(60));
    stream.set_read_timeout(patience).expect("a timeout");
    let body = wish_for_two();
    let request = format!(
        "POST {} HTTP/1.1\r\nhost: 127.0.0.1:{}\r\nx-learner: 1\r\n\
         accept: {LINES}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
        served.path,
        served.port,
        body.len()
    );
    stream.write_all(request.as_bytes()).expect("sent");
    BufReader::new(stream)
}

/// The next line of JSON, past the head and the framing of the parts.
fn line(caller: &mut BufReader<TcpStream>) -> DraftLine {
    let mut text = String::new();
    while !text.starts_with('{') {
        text.clear();
        let read = block_in_place(|| caller.read_line(&mut text));
        assert_ne!(read.expect("the app goes on"), 0, "closed early");
    }
    serde_json::from_str(&text).expect("a line")
}

async fn until_open(model: &ScriptedModel, calls: usize) {
    let started = Instant::now();
    while model.open() != calls {
        assert!(started.elapsed() < Duration::from_secs(5), "{calls} open");
        sleep(Duration::from_millis(10)).await;
    }
}

fn second_reply() -> String {
    let mut reply: Value = serde_json::from_str(&one()).expect("JSON");
    reply["questions"][0]["question"] = json!("Which word names people living together?");
    reply["questions"][0]["answer"] = json!("Society");
    reply.to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_caller_who_reads_is_not_given_up_while_the_model_thinks() {
    let model = ScriptedModel::saying([Ok(one()), Ok(second_reply())]).agreeing();
    let served = served(Arc::new(Slow(Arc::new(model)))).await;
    let mut caller = calling(&served);
    assert!(matches!(line(&mut caller), DraftLine::Question(_)));
    let first = Instant::now();
    assert!(matches!(line(&mut caller), DraftLine::Question(_)));
    assert!(first.elapsed() >= THINKING - Duration::from_secs(1));
    assert_eq!(line(&mut caller), DraftLine::End { made: 2 });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_caller_who_hangs_up_stops_the_model() {
    let replies = [Ok(one())];
    let model = Arc::new(ScriptedModel::silent_after(replies).agreeing());
    let served = served(model.clone()).await;
    let mut caller = calling(&served);
    line(&mut caller);
    until_open(&model, 1).await;
    drop(caller);
    until_open(&model, 0).await;
    let before_any_line = calling(&served);
    until_open(&model, 1).await;
    drop(before_any_line);
    until_open(&model, 0).await;
}
