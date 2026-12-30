use std::sync::Arc;

use contract::{
    BookId, CharRange, Code, Content, DraftsRequest, NewQuestion, PageIndex, QuestionKind, Wanted,
};
use engine::{Engine, ModelError};
use serde_json::json;
use tempfile::TempDir;
use testkit::ScriptedModel;
use testkit::samples::scope;

use crate::engine;

const SENTENCE: &str = "Habit is the enormous fly-wheel of society.";

fn reply(questions: &[(&str, &str, &str)]) -> Result<String, ModelError> {
    let question = |&(question, proof, answer): &(&str, &str, &str)| {
        json!({"proof": proof, "kind": "short", "question": question,
            "answer": answer, "wrong": []})
    };
    let questions: Vec<_> = questions.iter().map(question).collect();
    Ok(json!({ "questions": questions }).to_string())
}

fn bounds() -> Result<String, ModelError> {
    reply(&[("Which limit is kept?", "It keeps us in bounds", "Bounds")])
}

fn fly_wheel() -> Result<String, ModelError> {
    reply(&[(
        "What is the fly-wheel of society?",
        "enormous fly-wheel of society",
        "Habit",
    )])
}

fn scripted(replies: impl IntoIterator<Item = Result<String, ModelError>>) -> Arc<ScriptedModel> {
    Arc::new(ScriptedModel::saying(replies).agreeing())
}

/// A page wide enough for `line`, which is written small so that no word of
/// it falls off.
pub(crate) fn wide_page(line: &str) -> Vec<u8> {
    let content = format!("BT /F1 1 Tf 10 50 Td ({line}) Tj ET");
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 14000 100] /Contents 4 0 R \
         /Resources << /Font << /F1 5 0 R >> >> >>"
            .to_owned(),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
    ];
    testkit::pdf::file(&objects, "")
}

/// An engine with `model` and a book of the one page `text`.
async fn app(model: Arc<ScriptedModel>, text: &str) -> (TempDir, Engine, BookId) {
    let (dir, engine, _clock) = engine();
    let engine = engine.with_model(model);
    let pdf = wide_page(text);
    let (books, learner) = (engine.books(), scope(1));
    let added = books.add(&learner, "A book".into(), pdf.into()).await;
    let book = added.expect("the sample is a book").book.id;
    (dir, engine, book)
}

/// Asks for two questions about the first `length` characters of the page.
async fn ask(engine: &Engine, book: BookId, length: u32) -> Result<Vec<NewQuestion>, Code> {
    ask_range(engine, book, CharRange::new(0, length).expect("a range")).await
}

async fn ask_range(
    engine: &Engine,
    book: BookId,
    range: CharRange,
) -> Result<Vec<NewQuestion>, Code> {
    let request = DraftsRequest {
        page: PageIndex::new(0),
        range,
        wanted: Wanted::new(vec![QuestionKind::Typed], 2).expect("a fair wish"),
    };
    let made = engine.drafts().propose(&scope(1), book, request).await;
    made.map_err(|why| why.code)
}

fn length(text: &str) -> u32 {
    u32::try_from(text.chars().count()).expect("short")
}

#[tokio::test]
async fn each_draft_quotes_the_sentence_of_its_proof_with_its_boxes() {
    let text = format!("Men walk. {SENTENCE} It keeps us in bounds.");
    let model = scripted([fly_wheel(), bounds()]);
    let (_dir, engine, book) = app(model, &text).await;
    let made = ask(&engine, book, length(&text)).await.expect("two drafts");
    let texts: Vec<&str> = made.iter().map(|new| new.quotes[0].text.as_str()).collect();
    assert_eq!(texts, [SENTENCE, "It keeps us in bounds."]);
    let (books, learner) = (engine.books(), scope(1));
    for quote in made.iter().map(|new| &new.quotes[0]) {
        let again = books.quote(&learner, book, quote.page, quote.range).await;
        assert_eq!(again.as_ref().ok(), Some(quote));
    }
}

/// The one quote of the one draft that a model with one good question makes
/// about the whole of `text`.
async fn only_quote(text: &str) -> String {
    let model = scripted([fly_wheel(), reply(&[]), reply(&[])]);
    let (_dir, engine, book) = app(model, text).await;
    let made = ask(&engine, book, length(text)).await.expect("one draft");
    assert_eq!(made.len(), 1);
    made[0].quotes[0].text.clone()
}

#[tokio::test]
async fn a_whole_page_can_be_asked_about_and_the_quote_stays_short() {
    let text = format!("{}{SENTENCE}", "Men walk on. ".repeat(400));
    assert!(length(&text) > 5000);
    assert_eq!(only_quote(&text).await, SENTENCE);
}

#[tokio::test]
async fn a_sentence_too_long_to_save_is_quoted_by_the_words_of_the_proof() {
    let text = format!(
        "{}the enormous fly-wheel of society",
        "men walk and ".repeat(200)
    );
    assert_eq!(only_quote(&text).await, "enormous fly-wheel of society");
}

#[tokio::test]
async fn more_than_a_dense_page_is_refused_and_the_model_is_not_asked() {
    let text = "Men walk on. ".repeat(1000);
    let (_dir, engine, book) = app(scripted([]), &text).await;
    let refused = ask(&engine, book, length(&text)).await;
    assert_eq!(refused.map(|made| made.len()), Err(Code::Refused));
}

#[tokio::test(start_paused = true)]
async fn what_was_kept_survives_the_end_of_the_time() {
    let model = Arc::new(ScriptedModel::silent_after([fly_wheel()]).agreeing());
    let (_dir, engine, book) = app(model, SENTENCE).await;
    let began = tokio::time::Instant::now();
    let made = ask(&engine, book, length(SENTENCE)).await;
    assert_eq!(made.map(|made| made.len()), Ok(1));
    assert_eq!(began.elapsed().as_secs(), 120);
}

#[tokio::test]
async fn a_mark_is_read_in_its_sentence_with_the_title_and_what_stands_around() {
    let text = format!("Men walk. {SENTENCE} It keeps us in bounds.");
    let model = scripted([fly_wheel(), reply(&[]), reply(&[])]);
    let (_dir, engine, book) = app(model.clone(), &text).await;
    let made = ask_marked(&engine, book, &text, "Habit").await;
    assert_eq!(made.map(|made| made.len()), Ok(1));
    let input = model.writes()[0].input().to_owned();
    for data in [
        format!("<<<PAGE\n{SENTENCE}\n"),
        "<<<PAGE-TITLE\nA book\n".into(),
        "<<<PAGE-BEFORE\nMen walk.\n".into(),
        "<<<PAGE-AFTER\nIt keeps us in bounds.\n".into(),
        "<<<PAGE-MARKED\nHabit\n".into(),
    ] {
        assert!(input.contains(&data), "{data:?} in {input}");
    }
}

#[tokio::test]
async fn the_questions_of_the_book_are_told_to_the_model_without_the_rejected() {
    let second = bounds();
    let text = format!("{SENTENCE} It keeps us in bounds.");
    let model = scripted([fly_wheel(), second, reply(&[]), reply(&[]), reply(&[])]);
    let (_dir, engine, book) = app(model.clone(), &text).await;
    let made = ask(&engine, book, length(&text)).await.expect("two drafts");
    let (questions, learner) = (engine.questions(), scope(1));
    for new in made {
        questions.add(&learner, new).await.expect("saved");
    }
    let cards = questions.of_book(&learner, book).await.expect("two").cards;
    let rejected = cards[0].id;
    questions
        .reject(&learner, rejected)
        .await
        .expect("rejected");
    let kept = match &cards[1].content {
        Content::Typed(typed) => typed.prompt.clone(),
        other => panic!("a typed question, not {other:?}"),
    };
    let _again = ask(&engine, book, length(&text)).await;
    let input = model.writes()[2].input().to_owned();
    let written = input.split("<<<PAGE-WRITTEN\n").nth(1).expect("told");
    assert_eq!(written, format!("- {kept}\nPAGE-WRITTEN>>>"));
}

/// Asks for two questions about the words `marked` of the page.
async fn ask_marked(
    engine: &Engine,
    book: BookId,
    text: &str,
    marked: &str,
) -> Result<Vec<NewQuestion>, Code> {
    let start = length(&text[..text.find(marked).expect("on the page")]);
    let range = CharRange::new(start, start + length(marked)).expect("a range");
    ask_range(engine, book, range).await
}
