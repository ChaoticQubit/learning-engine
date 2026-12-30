use std::sync::Arc;

use contract::{BookId, HighlightId};
use gateway_store::{Question, Store, StoreError};

use super::case::{Case, Outcome, Why, cases, equal, mine, other, refused};
use super::marks::{keep, with_one_mark};
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        a_question_names_the_mark_it_came_from,
        a_question_names_only_a_mark_of_its_book,
        a_mark_that_a_question_names_is_not_dropped,
        removing_a_book_leaves_the_questions_of_others,
    ]
}

/// Gives my learner the book of 1 with the mark 1.
async fn marked(store: &dyn Store) -> Result<(BookId, HighlightId), Why> {
    let video = with_one_mark(store).await?;
    Ok((video.book, samples::id(1)))
}

fn from_mark(number: u128, book: Option<BookId>, mark: HighlightId) -> Question {
    Question {
        book,
        mark: Some(mark),
        ..samples::question(number)
    }
}

/// Saves the question 1 about the mark of `marked`.
async fn asked(store: &dyn Store) -> Result<(BookId, HighlightId, Question), Why> {
    let (book, mark) = marked(store).await?;
    let question = from_mark(1, Some(book), mark);
    let questions = std::slice::from_ref(&question);
    store.add_questions(&mine(), questions, &[]).await?;
    Ok((book, mark, question))
}

async fn a_question_names_the_mark_it_came_from(store: Arc<dyn Store>) -> Outcome {
    let (_, _, question) = asked(&*store).await?;
    let questions = std::slice::from_ref(&question);
    store.add_questions(&mine(), questions, &[]).await?;
    let without = Question {
        mark: None,
        ..question.clone()
    };
    let changed = store.add_questions(&mine(), &[without], &[]).await;
    refused(changed, &StoreError::Duplicate, "the same id, no mark")?;
    let kept = store.question(&mine(), question.id).await?;
    equal(kept, Some(question), "the question")
}

async fn a_question_names_only_a_mark_of_its_book(store: Arc<dyn Store>) -> Outcome {
    let (book, mark) = marked(&*store).await?;
    let second = samples::book(2);
    store.add_book(&mine(), &second, &[], &[]).await?;
    let good = from_mark(1, Some(book), mark);
    let wrong = [
        from_mark(2, Some(book), samples::id(9)),
        from_mark(3, Some(second.id), mark),
        from_mark(4, None, mark),
    ];
    for question in wrong {
        let batch = [good.clone(), question];
        let added = store
            .add_questions(&mine(), &batch, &[samples::job(1)])
            .await;
        refused(added, &StoreError::NotFound, "a mark that is not there")?;
    }
    let theirs = from_mark(5, Some(book), mark);
    let added = store.add_questions(&other(), &[theirs], &[]).await;
    refused(added, &StoreError::NotFound, "my mark for another learner")?;
    equal(store.question(&mine(), good.id).await?, None, "none saved")?;
    equal(store.jobs(&mine()).await?, Vec::new(), "no job")
}

async fn a_mark_that_a_question_names_is_not_dropped(store: Arc<dyn Store>) -> Outcome {
    let (book, mark, _) = asked(&*store).await?;
    let video = samples::video(1, book).id;
    keep(&*store, video, 0, 3, &[]).await?;
    equal(named(&*store, book).await?, vec![mark], "read again")?;
    store.remove_video(&mine(), video).await?;
    equal(named(&*store, book).await?, vec![mark], "without its video")
}

/// The ids of the marks of my book.
async fn named(store: &dyn Store, book: BookId) -> Result<Vec<HighlightId>, StoreError> {
    let marks = store.marks(&mine(), book).await?;
    Ok(marks.iter().map(|mark| mark.found.id).collect())
}

async fn removing_a_book_leaves_the_questions_of_others(store: Arc<dyn Store>) -> Outcome {
    let (book, _) = marked(&*store).await?;
    let theirs = Question {
        book: Some(book),
        ..samples::question(1)
    };
    let questions = std::slice::from_ref(&theirs);
    store.add_questions(&other(), questions, &[]).await?;
    store.remove_book(&mine(), book).await?;
    let kept = store.question(&other(), theirs.id).await?;
    equal(kept, Some(theirs), "the question of another learner")
}
