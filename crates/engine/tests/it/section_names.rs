use std::ops::Range;
use std::sync::Arc;

use contract::{CharRange, DraftsRequest, PageIndex, Place, QuestionKind, SectionRole, Wanted};
use gateway_store::{LibraryStore, StoredSection};
use store_sqlite::SqliteStore;
use testkit::ScriptedModel;
use testkit::samples::scope;

use crate::marked_book::{Marked, with_marks};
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
    told_on(LINE, 6..8, sections).await
}

/// What the model is told about these characters of the second page
/// of a book with these sections.
async fn told_on(line: &str, mark: Range<u32>, sections: &[Entry]) -> String {
    let nothing = || Ok(r#"{"questions":[]}"#.to_owned());
    let model = Arc::new(ScriptedModel::saying([nothing(), nothing(), nothing()]));
    let (dir, engine, _clock) = engine();
    let engine = engine.with_model(model.clone());
    let book = add_pdf(&engine, testkit::pdf::of_pages(&["Front.", line])).await;
    let store = SqliteStore::open(dir.path().join("db")).expect("the database");
    let sections: Vec<_> = sections.iter().map(stored).collect();
    let set = store.set_sections(&scope(1), book, &sections).await;
    set.expect("the sections are saved");
    let request = DraftsRequest {
        page: PageIndex::new(1),
        range: CharRange::new(mark.start, mark.end).expect("a range"),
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

/// The section named to the model for a marked word of the sentence after the
/// heading `Ingrained Ways`, on a page that begins in the chapter `Rivers`.
async fn told_after_the_heading(line: &str) -> String {
    let at = |words: &str| u32::try_from(line.find(words).expect("on the page")).expect("short");
    let sections = [
        ("Rivers", 0, 1, 0),
        ("Ingrained Ways", 0, 1, at("Ingrained Ways")),
    ];
    let mark = at("Habit")..at("Habit") + 5;
    let input = told_on(line, mark, &sections).await;
    let (_, after) = input.split_once("-SECTION\n").expect("a section is told");
    after.lines().next().expect("its name").to_owned()
}

#[tokio::test]
async fn a_mark_under_a_numbered_heading_is_told_the_section_it_stands_in() {
    let line = "Sea. 2.2 Ingrained Ways Habit.";

    assert_eq!(told_after_the_heading(line).await, "Ingrained Ways");
}

#[tokio::test]
async fn a_mark_is_told_its_section_when_no_full_stop_precedes_the_heading() {
    let line = "Oder Ingrained Ways Habit.";

    assert_eq!(told_after_the_heading(line).await, "Ingrained Ways");
}

#[tokio::test]
async fn a_kept_mark_is_told_the_section_it_starts_in() {
    let line = "Oder Ingrained Ways Habit.";
    let nothing = || Ok(r#"{"questions":[]}"#.to_owned());
    let replies = std::iter::repeat_with(nothing).take(6);
    let model = Arc::new(ScriptedModel::saying(replies).agreeing());
    let (dir, engine, _clock) = engine();
    let engine = with_marks(engine.with_model(model.clone()), dir.path());
    let made = Marked::new(&engine, dir.path(), line, &[&[(20, 25)]]).await;
    let sections = [("Rivers", 0, 0, 0), ("Ingrained Ways", 0, 0, 5)];
    let sections: Vec<_> = sections.iter().map(stored).collect();
    let learner = scope(1);
    let set = made.store.set_sections(&learner, made.book, &sections);
    set.await.expect("the sections are saved");
    let writer = engine.mark_writer().expect("switched on");
    writer.start(&scope(1), made.book).await.expect("started");

    writer.write_next().await.expect("one mark is written");

    let input = model.writes()[0].input().to_owned();
    let (_, after) = input.split_once("-SECTION\n").expect("a section is told");
    assert_eq!(after.lines().next(), Some("Ingrained Ways"));
}
