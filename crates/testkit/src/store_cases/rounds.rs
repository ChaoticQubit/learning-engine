use std::sync::Arc;

use contract::{BookId, CharRange, Grade, PageIndex, Place, QuestionState, Quote, Rect, Timestamp};
use gateway_store::{Drawn, Part, Question, Span, Store};

use super::case::{Case, Outcome, Why, at, cases, equal, memory, mine, other};
use super::marked_rounds;
use crate::samples;

const NOW: Timestamp = Timestamp::from_millis(100_000);

pub(super) fn cases() -> Vec<Case> {
    let mut all = cases![
        a_round_has_what_is_due_and_then_the_weakest,
        an_unsure_answer_does_not_make_a_question_stronger,
        only_active_questions_are_in_a_round,
        a_whole_book_is_all_of_its_questions,
        a_span_takes_the_places_from_its_start_up_to_its_end,
        a_question_chosen_twice_comes_once,
        no_choice_is_everything_that_is_due,
        the_limit_cuts_the_questions_and_not_the_counts,
    ];
    all.extend(marked_rounds::cases());
    all
}

fn book() -> BookId {
    samples::id(1)
}

pub(super) fn standing(number: u128, page: u32, character: u32) -> Result<Question, Why> {
    Ok(Question {
        book: Some(book()),
        quotes: vec![Quote {
            text: "words".to_owned(),
            page: PageIndex::new(page),
            range: CharRange::new(character, character + 5)?,
            boxes: vec![Rect::new(0.1, 0.2, 0.3, 0.4)?],
        }],
        ..samples::question(number)
    })
}

fn without_a_place(number: u128) -> Result<Question, Why> {
    Ok(Question {
        quotes: Vec::new(),
        ..standing(number, 0, 0)?
    })
}

async fn add(store: &Arc<dyn Store>, questions: &[Question]) -> Outcome {
    store.add_questions(&mine(), questions, &[]).await?;
    Ok(())
}

/// Answers `number` at `last` milliseconds, which makes it due at `due`.
async fn answered(store: &Arc<dyn Store>, number: u128, last: u64, due: i64) -> Outcome {
    let answer = samples::answer(last, samples::id(number));
    let memory = Some(memory(due)?);
    store.record_answer(&mine(), &answer, memory).await?;
    Ok(())
}

fn place(page: u32, character: u32) -> Place {
    Place {
        page: PageIndex::new(page),
        character,
    }
}

fn spans(pairs: &[(Place, Option<Place>)]) -> Part {
    let span = |&(from, to)| Span { from, to };
    Part {
        book: book(),
        spans: Some(pairs.iter().map(span).collect()),
        marked: false,
    }
}

fn whole(book: BookId) -> Part {
    Part {
        book,
        spans: None,
        marked: false,
    }
}

fn numbers(drawn: &Drawn) -> Vec<u128> {
    let ids = drawn.questions.iter().map(|question| question.id);
    ids.map(|id| id.uuid().as_u128()).collect()
}

/// Draws up to 200 of `chosen` and checks which came, in order, and the counts.
async fn draws(
    store: &Arc<dyn Store>,
    chosen: &[Part],
    want: &[u128],
    total: u32,
    due: u32,
) -> Outcome {
    let drawn = store.round(&mine(), chosen, NOW, 200).await?;
    equal(numbers(&drawn), want.to_vec(), "the questions")?;
    equal((drawn.total, drawn.due), (total, due), "total and due")
}

/// 2 and 6 are due, 1 is new. 3 has waited half of its time, 4 most of it and
/// 5 almost none.
async fn mixed(store: &Arc<dyn Store>) -> Outcome {
    let questions: Result<Vec<_>, _> = (1..=6).map(|number| standing(number, 0, 0)).collect();
    add(store, &questions?).await?;
    answered(store, 2, 11, 90_000).await?;
    answered(store, 3, 10, 200_000).await?;
    answered(store, 4, 20, 110_000).await?;
    answered(store, 5, 99_999, 101_000_000).await?;
    answered(store, 6, 12, 80_000).await
}

async fn a_round_has_what_is_due_and_then_the_weakest(store: Arc<dyn Store>) -> Outcome {
    mixed(&store).await?;
    draws(&store, &[whole(book())], &[6, 2, 1, 4, 3, 5], 6, 3).await
}

async fn an_unsure_answer_does_not_make_a_question_stronger(store: Arc<dyn Store>) -> Outcome {
    add(&store, &[standing(1, 0, 0)?, standing(2, 0, 0)?]).await?;
    answered(&store, 1, 50_000, 200_000).await?;
    answered(&store, 2, 10, 200_000).await?;
    let mut unsure = samples::answer(99_000, samples::id(2));
    unsure.grade = Grade::Unsure;
    store.record_answer(&mine(), &unsure, None).await?;
    draws(&store, &[whole(book())], &[2, 1], 2, 0).await
}

async fn only_active_questions_are_in_a_round(store: Arc<dyn Store>) -> Outcome {
    let in_state = |number, state| {
        let made = standing(number, 0, 0);
        made.map(|question| Question { state, ..question })
    };
    let questions = [
        in_state(1, QuestionState::Active)?,
        in_state(2, QuestionState::Draft)?,
        in_state(3, QuestionState::Rejected)?,
        in_state(4, QuestionState::Suspended)?,
    ];
    add(&store, &questions).await?;
    draws(&store, &[whole(book())], &[1], 1, 1).await?;
    draws(&store, &[], &[1], 1, 1).await
}

async fn a_whole_book_is_all_of_its_questions(store: Arc<dyn Store>) -> Outcome {
    let nowhere = without_a_place(1)?;
    let elsewhere = Question {
        book: Some(samples::id(2)),
        ..standing(3, 0, 0)?
    };
    add(&store, &[nowhere, standing(2, 9, 0)?, elsewhere]).await?;
    let theirs = standing(4, 0, 0)?;
    store.add_questions(&other(), &[theirs], &[]).await?;
    draws(&store, &[whole(book())], &[1, 2], 2, 2).await?;
    let both = [whole(book()), whole(samples::id(2))];
    draws(&store, &both, &[1, 2, 3], 3, 3).await
}

async fn a_span_takes_the_places_from_its_start_up_to_its_end(store: Arc<dyn Store>) -> Outcome {
    let questions = [
        without_a_place(1)?,
        standing(2, 1, 9)?,
        standing(3, 2, 0)?,
        standing(4, 2, 500)?,
        standing(5, 3, 7)?,
        standing(6, 3, 8)?,
        standing(7, 8, 0)?,
    ];
    add(&store, &questions).await?;
    let middle = spans(&[(place(2, 0), Some(place(3, 8)))]);
    draws(&store, &[middle], &[3, 4, 5], 3, 3).await?;
    let ends = spans(&[(place(0, 0), Some(place(2, 0))), (place(3, 8), None)]);
    draws(&store, &[ends], &[2, 6, 7], 3, 3).await?;
    draws(&store, &[spans(&[])], &[], 0, 0).await
}

async fn a_question_chosen_twice_comes_once(store: Arc<dyn Store>) -> Outcome {
    add(&store, &[standing(1, 1, 0)?, standing(2, 5, 0)?]).await?;
    let early = (place(0, 0), Some(place(3, 0)));
    let twice = spans(&[early, early, (place(1, 0), None)]);
    draws(&store, std::slice::from_ref(&twice), &[1, 2], 2, 2).await?;
    let again = [whole(book()), twice, whole(book())];
    draws(&store, &again, &[1, 2], 2, 2).await
}

async fn no_choice_is_everything_that_is_due(store: Arc<dyn Store>) -> Outcome {
    mixed(&store).await?;
    let without_a_book = samples::question(7);
    add(&store, &[without_a_book]).await?;
    draws(&store, &[], &[6, 2, 1, 7], 4, 4).await?;
    let drawn = store.round(&mine(), &[], at(0), 200).await?;
    equal((drawn.total, drawn.due), (2, 2), "before anything is due")
}

async fn the_limit_cuts_the_questions_and_not_the_counts(store: Arc<dyn Store>) -> Outcome {
    mixed(&store).await?;
    let cuts: [(u32, &[u128]); 4] = [(0, &[]), (1, &[6]), (3, &[6, 2, 1]), (4, &[6, 2, 1, 4])];
    for (limit, want) in cuts {
        let drawn = store.round(&mine(), &[whole(book())], NOW, limit).await?;
        equal(numbers(&drawn), want.to_vec(), "the questions")?;
        equal((drawn.total, drawn.due), (6, 3), "total and due")?;
    }
    Ok(())
}
