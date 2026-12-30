use std::sync::Arc;

use contract::{CharRange, DraftsRequest, PageIndex, QuestionKind, Wanted};
use testkit::ScriptedModel;
use testkit::samples::scope;

use crate::{add_pdf, engine};

const LINE: &str = "Habit is the enormous fly-wheel of society.";

#[tokio::test]
async fn the_model_is_told_the_chapter_a_passage_stands_in() {
    let nothing = || Ok(r#"{"questions":[]}"#.to_owned());
    let model = Arc::new(ScriptedModel::saying([nothing(), nothing(), nothing()]));
    let (_dir, engine, _clock) = engine();
    let engine = engine.with_model(model.clone());
    let pdf = testkit::pdf::outlined(
        &["Front.", LINE],
        &[("Opening", 0), ("Of Ingrained Ways", 1)],
    );
    let book = add_pdf(&engine, pdf).await;
    let request = DraftsRequest {
        page: PageIndex::new(1),
        range: CharRange::new(0, 5).expect("a range"),
        wanted: Wanted::new(vec![QuestionKind::Typed], 1).expect("a fair wish"),
    };
    let made = engine.drafts().propose(&scope(1), book, request).await;
    assert_eq!(made.map(|made| made.len()), Ok(0));
    let asked = model.writes();
    assert!(asked[0].input().contains("Of Ingrained Ways"));
    assert!(!asked[0].input().contains("Opening"));
}
