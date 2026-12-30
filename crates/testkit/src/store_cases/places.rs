use std::sync::Arc;

use contract::{BookId, CharRange, PageIndex, Place, QuestionState, Quote, Rect};
use gateway_store::{PlacedQuestion, Question, Store};

use super::case::{Case, Outcome, Why, at, cases, equal, memory, mine, other};
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        a_question_stands_at_the_start_of_its_first_quote,
        a_question_has_its_state_and_its_due_time,
        other_books_and_learners_are_left_out,
    ]
}

fn quote(page: u32, start: u32) -> Result<Quote, Why> {
    Ok(Quote {
        text: "words".to_owned(),
        page: PageIndex::new(page),
        range: CharRange::new(start, start + 5)?,
        boxes: vec![Rect::new(0.1, 0.2, 0.3, 0.4)?],
    })
}

fn of_book(number: u128, book: BookId, quotes: Vec<Quote>) -> Question {
    Question {
        book: Some(book),
        quotes,
        ..samples::question(number)
    }
}

fn standing(page: u32, character: u32) -> PlacedQuestion {
    PlacedQuestion {
        place: Some(Place {
            page: PageIndex::new(page),
            character,
        }),
        state: QuestionState::Active,
        due: None,
    }
}

async fn a_question_stands_at_the_start_of_its_first_quote(store: Arc<dyn Store>) -> Outcome {
    let book = samples::id(1);
    let questions = [
        of_book(1, book, vec![quote(4, 9)?, quote(1, 0)?]),
        of_book(2, book, Vec::new()),
        of_book(3, book, vec![quote(4, 2)?]),
    ];
    store.add_questions(&mine(), &questions, &[]).await?;
    let nowhere = PlacedQuestion {
        place: None,
        ..standing(0, 0)
    };
    let want = vec![nowhere, standing(4, 2), standing(4, 9)];
    equal(store.question_places(&mine(), book).await?, want, "places")
}

/// Saves the question and the answer 1 to it, after which it is due at `due`.
pub(super) async fn save_answered(store: &dyn Store, question: &Question, due: i64) -> Outcome {
    let questions = std::slice::from_ref(question);
    store.add_questions(&mine(), questions, &[]).await?;
    let answer = samples::answer(1, question.id);
    let remembered = Some(memory(due)?);
    store.record_answer(&mine(), &answer, remembered).await?;
    Ok(())
}

async fn a_question_has_its_state_and_its_due_time(store: Arc<dyn Store>) -> Outcome {
    let book = samples::id(1);
    let question = of_book(1, book, vec![quote(0, 3)?]);
    save_answered(&*store, &question, 50).await?;
    store
        .set_state(&mine(), question.id, QuestionState::Suspended)
        .await?;
    let want = PlacedQuestion {
        state: QuestionState::Suspended,
        due: Some(at(50)),
        ..standing(0, 3)
    };
    equal(
        store.question_places(&mine(), book).await?,
        vec![want],
        "it",
    )
}

async fn other_books_and_learners_are_left_out(store: Arc<dyn Store>) -> Outcome {
    let book = samples::id(1);
    let mine_there = of_book(1, book, vec![quote(0, 1)?]);
    let elsewhere = of_book(2, samples::id(2), vec![quote(0, 2)?]);
    store
        .add_questions(&mine(), &[mine_there, elsewhere], &[])
        .await?;
    let theirs = of_book(3, book, vec![quote(0, 3)?]);
    store.add_questions(&other(), &[theirs], &[]).await?;
    let found = store.question_places(&mine(), book).await?;
    equal(found, vec![standing(0, 1)], "places")
}
