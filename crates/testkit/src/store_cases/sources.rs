use std::sync::Arc;

use contract::{BookId, HighlightId};
use gateway_store::{Question, Store, StoreError};

use super::case::{Case, Outcome, Why, cases, equal, mine, other, refused};
use super::marks::with_one_mark;
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        a_question_names_the_mark_it_came_from,
        a_question_names_only_a_mark_of_its_book,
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

async fn a_question_names_the_mark_it_came_from(store: Arc<dyn Store>) -> Outcome {
    let (book, mark) = marked(&*store).await?;
    let question = from_mark(1, Some(book), mark);
    let questions = std::slice::from_ref(&question);
    store.add_questions(&mine(), questions, &[]).await?;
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
