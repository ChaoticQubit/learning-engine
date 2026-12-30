use std::sync::Arc;

use contract::{BookId, HighlightId, MarkState, PageIndex, Place, Scope};
use gateway_store::{FilmedPage, PageReading, Part, Question, QuestionState, Span, Store};

use super::case::{Case, Outcome, Why, cases, equal, memory, mine, other};
use super::marks::{filmed, keep, mark};
use super::rounds::standing;
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        a_marks_round_has_the_questions_of_kept_marks,
        a_marks_round_may_be_of_a_part_of_a_book,
        a_question_that_names_no_mark_is_tied_and_only_its_mark_changes,
        a_question_that_names_a_mark_keeps_it,
        a_question_is_tied_only_to_a_mark_of_its_book,
        another_learners_question_and_mark_are_not_tied,
    ]
}

fn book() -> BookId {
    samples::id(1)
}

fn naming(number: u128, book: u128, named: Option<u128>) -> Result<Question, Why> {
    let page = u32::try_from(number).unwrap_or_default();
    Ok(Question {
        book: Some(samples::id(book)),
        mark: named.map(samples::id),
        ..standing(number, page, 0)?
    })
}

async fn say(store: &dyn Store, mark: u128, state: MarkState) -> Outcome {
    let mark: HighlightId = samples::id(mark);
    store.set_mark_state(&mine(), mark, state).await?;
    Ok(())
}

/// A second book with the kept mark 4.
async fn another_book(store: &dyn Store) -> Outcome {
    let book = samples::book(2);
    store.add_book(&mine(), &book, &[], &[]).await?;
    let video = samples::video(2, book.id);
    store.add_video(&mine(), &video, &[]).await?;
    let read = PageReading::Read {
        page: PageIndex::new(0),
        marks: vec![mark(4, &[(0, 4)])?],
        few_frames: false,
    };
    let filmed = FilmedPage::new(0, read)?;
    store.keep_page(&mine(), video.id, &filmed).await?;
    say(store, 4, MarkState::Kept).await
}

/// Marks 1 and 3 are kept and 2 was removed after its question was saved.
/// Question 3 is set aside, 4 names no mark and 5 is of the other book.
async fn marked(store: &dyn Store) -> Outcome {
    let video = filmed(store, 1).await?;
    let marks = [
        mark(1, &[(0, 4)])?,
        mark(2, &[(10, 14)])?,
        mark(3, &[(20, 24)])?,
    ];
    keep(store, video.id, 0, 0, &marks).await?;
    for number in 1..=3 {
        say(store, number, MarkState::Kept).await?;
    }
    another_book(store).await?;
    let set_aside = Question {
        state: QuestionState::Suspended,
        ..naming(3, 1, Some(3))?
    };
    let questions = [
        naming(1, 1, Some(1))?,
        naming(2, 1, Some(2))?,
        set_aside,
        naming(4, 1, None)?,
        naming(5, 2, Some(4))?,
        naming(6, 1, Some(3))?,
    ];
    store.add_questions(&mine(), &questions, &[]).await?;
    say(store, 2, MarkState::Removed).await
}

fn part(book: BookId, marked: bool) -> Part {
    Part {
        book,
        spans: None,
        marked,
    }
}

async fn draws(store: &dyn Store, chosen: &[Part], want: &[u128]) -> Outcome {
    let now = contract::Timestamp::from_millis(100_000);
    let drawn = store.round(&mine(), chosen, now, 200).await?;
    let ids = drawn.questions.iter().map(|question| question.id);
    let got: Vec<u128> = ids.map(|id| id.uuid().as_u128()).collect();
    equal(got, want.to_vec(), "the questions")?;
    let total = u32::try_from(want.len()).unwrap_or_default();
    equal((drawn.total, drawn.due), (total, total), "total and due")
}

async fn a_marks_round_has_the_questions_of_kept_marks(store: Arc<dyn Store>) -> Outcome {
    marked(&*store).await?;
    let other = samples::id(2);
    draws(&*store, &[part(book(), true)], &[1, 6]).await?;
    draws(&*store, &[part(book(), false)], &[1, 2, 4, 6]).await?;
    let both = [part(book(), true), part(other, true)];
    draws(&*store, &both, &[1, 5, 6]).await?;
    let again = [part(book(), true), part(book(), false)];
    draws(&*store, &again, &[1, 2, 4, 6]).await
}

async fn a_marks_round_may_be_of_a_part_of_a_book(store: Arc<dyn Store>) -> Outcome {
    marked(&*store).await?;
    let from = |page| Place {
        page: PageIndex::new(page),
        character: 0,
    };
    let early = Span {
        from: from(0),
        to: Some(from(5)),
    };
    let spans = Part {
        spans: Some(vec![early]),
        ..part(book(), true)
    };
    draws(&*store, &[spans], &[1]).await
}

async fn held(store: &dyn Store, scope: &Scope, number: u128) -> Result<Question, Why> {
    let found = store.question(scope, samples::id(number)).await?;
    found.ok_or_else(|| Why(format!("question {number} is gone")))
}

async fn ties(store: &dyn Store, scope: &Scope, question: u128, mark: u128, want: bool) -> Outcome {
    let tied = store.tie_mark(scope, samples::id(question), samples::id(mark));
    equal(tied.await?, want, "whether it tied")
}

async fn a_question_that_names_no_mark_is_tied_and_only_its_mark_changes(
    store: Arc<dyn Store>,
) -> Outcome {
    marked(&*store).await?;
    let before = held(&*store, &mine(), 4).await?;
    let answered = samples::answer(1, before.id);
    store
        .record_answer(&mine(), &answered, Some(memory(5)?))
        .await?;
    let remembered = store.memory(&mine(), before.id).await?;
    draws(&*store, &[part(book(), true)], &[1, 6]).await?;

    ties(&*store, &mine(), 4, 1, true).await?;
    let named = Question {
        mark: Some(samples::id(1)),
        ..before
    };
    equal(held(&*store, &mine(), 4).await?, named, "the question")?;
    let kept = store.memory(&mine(), samples::id(4)).await?;
    equal(kept, remembered, "the memory")?;
    draws(&*store, &[part(book(), true)], &[4, 1, 6]).await?;
    ties(&*store, &mine(), 4, 1, false).await
}

async fn a_question_that_names_a_mark_keeps_it(store: Arc<dyn Store>) -> Outcome {
    marked(&*store).await?;
    for question in [1, 2] {
        let before = held(&*store, &mine(), question).await?;
        ties(&*store, &mine(), question, 3, false).await?;
        equal(held(&*store, &mine(), question).await?, before, "kept")?;
    }
    Ok(())
}

async fn a_question_is_tied_only_to_a_mark_of_its_book(store: Arc<dyn Store>) -> Outcome {
    marked(&*store).await?;
    let before = held(&*store, &mine(), 4).await?;
    ties(&*store, &mine(), 4, 4, false).await?;
    ties(&*store, &mine(), 4, 99, false).await?;
    ties(&*store, &mine(), 99, 1, false).await?;
    equal(held(&*store, &mine(), 4).await?, before, "not tied")
}

async fn another_learners_question_and_mark_are_not_tied(store: Arc<dyn Store>) -> Outcome {
    marked(&*store).await?;
    ties(&*store, &other(), 4, 1, false).await?;
    let theirs = naming(7, 1, None)?;
    store
        .add_questions(&other(), std::slice::from_ref(&theirs), &[])
        .await?;
    ties(&*store, &other(), 7, 1, false).await?;
    ties(&*store, &mine(), 7, 1, false).await?;
    equal(held(&*store, &other(), 7).await?, theirs, "not tied")?;
    equal(held(&*store, &mine(), 4).await?.mark, None, "mine")
}
