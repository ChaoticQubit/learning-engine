use std::sync::Arc;

use contract::{CharRange, DraftsRequest, PageIndex, Place, QuestionKind, SectionRole, Wanted};
use gateway_store::{LibraryStore, StoredSection};
use store_sqlite::SqliteStore;
use testkit::ScriptedModel;
use testkit::samples::scope;

use crate::{add_pdf, engine};

const LINE: &str = "Habit is the enormous fly-wheel of society.";

/// A section by its title, its level and the page and character it starts at.
type Entry = (&'static str, u8, u32, u32);

fn stored(&(title, level, page, character): &Entry) -> StoredSection {
    StoredSection {
        title: title.into(),
        level,
        role: if level == 0 {
            SectionRole::Chapter
        } else {
            SectionRole::Other
        },
        start: Place {
            page: PageIndex::new(page),
            character,
        },
    }
}

/// What the model is told about a sentence that begins the second page
/// of a book with these sections.
async fn told_with(sections: &[Entry]) -> String {
    let nothing = || Ok(r#"{"questions":[]}"#.to_owned());
    let model = Arc::new(ScriptedModel::saying([nothing(), nothing(), nothing()]));
    let (dir, engine, _clock) = engine();
    let engine = engine.with_model(model.clone());
    let book = add_pdf(&engine, testkit::pdf::of_pages(&["Front.", LINE])).await;
    let store = SqliteStore::open(dir.path().join("db")).expect("the database");
    let sections: Vec<_> = sections.iter().map(stored).collect();
    let set = store.set_sections(&scope(1), book, &sections).await;
    set.expect("the sections are saved");
    let request = DraftsRequest {
        page: PageIndex::new(1),
        range: CharRange::new(6, 8).expect("a range"),
        wanted: Wanted::new(vec![QuestionKind::Typed], 1).expect("a fair wish"),
    };
    let made = engine.drafts().propose(&scope(1), book, request).await;
    assert_eq!(made.map(|made| made.len()), Ok(0));
    model.writes()[0].input().to_owned()
}

#[tokio::test]
async fn the_model_is_told_the_chapter_a_passage_stands_in() {
    let told = told_with(&[("Opening", 0, 0, 0), ("Ingrained Ways", 0, 1, 0)]).await;

    assert!(told.contains("Ingrained Ways"));
    assert!(!told.contains("Opening"));
}

#[tokio::test]
async fn of_two_chapters_that_start_together_the_later_one_is_told() {
    let told = told_with(&[
        ("Rivers", 0, 1, 0),
        ("Floods", 1, 1, 0),
        ("Ingrained Ways", 0, 1, 0),
    ])
    .await;

    assert!(told.contains("Ingrained Ways"));
    assert!(!told.contains("Rivers"));
    assert!(!told.contains("Floods"));
}

#[tokio::test]
async fn the_section_told_is_one_of_the_chapter_told() {
    let told = told_with(&[
        ("Rivers", 0, 1, 0),
        ("Ingrained Ways", 0, 1, 0),
        ("Fly-wheels", 1, 1, 0),
    ])
    .await;

    assert!(told.contains("Ingrained Ways: Fly-wheels"));
}

#[tokio::test]
async fn a_section_that_starts_before_its_chapter_is_not_told() {
    let told = told_with(&[("Ingrained Ways", 0, 1, 0), ("Stray", 1, 0, 0)]).await;

    assert!(told.contains("Ingrained Ways"));
    assert!(!told.contains("Stray"));
}
