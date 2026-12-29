use std::sync::Arc;

use contract::{BookId, CharRange, Origin, PageIndex, QuestionId, Quote, Rect};
use gateway_store::{Question, QuestionState, Store, StoreError};

use super::case::{Case, Outcome, Why, at, cases, equal, memory, mine, other, refused};
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        a_question_reads_back,
        adding_a_known_question_keeps_its_state,
        a_question_id_with_other_content_is_a_duplicate,
        the_first_of_a_question_twice_counts,
        two_contents_for_one_question_save_nothing,
        new_questions_are_saved_with_their_jobs_beside_known_ones,
        another_learners_question_id_cannot_be_used,
        another_learners_question_is_unknown,
        an_unknown_question_is_not_found,
        set_state_changes_only_the_state,
        a_books_questions_come_back_in_every_state_by_id,
        only_the_questions_of_the_book_are_listed,
        an_unknown_book_has_no_questions,
    ]
}

pub(super) async fn add(store: &dyn Store, question: &Question) -> Result<(), StoreError> {
    store
        .add_questions(&mine(), std::slice::from_ref(question), &[])
        .await
}

/// Saves question `number` for my learner.
pub(super) async fn asked(store: &dyn Store, number: u128) -> Result<Question, StoreError> {
    let question = samples::question(number);
    add(store, &question).await?;
    Ok(question)
}

async fn saved(store: &dyn Store, id: QuestionId) -> Result<Option<Question>, StoreError> {
    store.question(&mine(), id).await
}

fn suspended(question: &Question) -> Question {
    Question {
        state: QuestionState::Suspended,
        ..question.clone()
    }
}

fn quote() -> Result<Quote, Why> {
    Ok(Quote {
        text: "hi".to_owned(),
        page: PageIndex::new(0),
        range: CharRange::new(0, 2)?,
        boxes: vec![Rect::new(0.0, 0.0, 0.5, 1.0)?],
    })
}

async fn a_question_reads_back(store: Arc<dyn Store>) -> Outcome {
    let question = Question {
        book: Some(samples::id(1)),
        origin: Origin::UserNote,
        quotes: vec![quote()?],
        state: QuestionState::Draft,
        ..samples::question(1)
    };
    add(&*store, &question).await?;
    let read = saved(&*store, question.id).await?;
    equal(read, Some(question), "question")
}

async fn adding_a_known_question_keeps_its_state(store: Arc<dyn Store>) -> Outcome {
    let question = asked(&*store, 1).await?;
    add(&*store, &suspended(&question)).await?;
    let read = saved(&*store, question.id).await?;
    equal(read, Some(question), "question")
}

fn changed_questions(question: &Question) -> Result<Vec<Question>, Why> {
    let with = |change: fn(&mut Question)| {
        let mut changed = question.clone();
        change(&mut changed);
        changed
    };
    let quoted = Question {
        quotes: vec![quote()?],
        ..question.clone()
    };
    Ok(vec![
        with(|q| q.book = Some(samples::id(5))),
        with(|q| q.format = "other".to_owned()),
        with(|q| q.content = "{}".to_owned()),
        with(|q| q.origin = Origin::BeyondBook),
        quoted,
    ])
}

async fn a_question_id_with_other_content_is_a_duplicate(store: Arc<dyn Store>) -> Outcome {
    let question = asked(&*store, 1).await?;
    for changed in changed_questions(&question)? {
        let answer = add(&*store, &changed).await;
        refused(answer, &StoreError::Duplicate, "other content")?;
        let read = saved(&*store, question.id).await?;
        equal(read, Some(question.clone()), "question")?;
    }
    Ok(())
}

async fn the_first_of_a_question_twice_counts(store: Arc<dyn Store>) -> Outcome {
    let question = samples::question(1);
    let twice = [question.clone(), suspended(&question)];
    store.add_questions(&mine(), &twice, &[]).await?;
    let read = saved(&*store, question.id).await?;
    equal(read, Some(question), "question")
}

async fn two_contents_for_one_question_save_nothing(store: Arc<dyn Store>) -> Outcome {
    let (first, second) = (samples::question(1), samples::question(2));
    let torn = Question {
        content: "{}".to_owned(),
        ..second.clone()
    };
    let batch = [first.clone(), second.clone(), torn];
    let answer = store
        .add_questions(&mine(), &batch, &[samples::job(1)])
        .await;
    refused(answer, &StoreError::Duplicate, "two contents")?;
    equal(saved(&*store, first.id).await?, None, "first")?;
    equal(saved(&*store, second.id).await?, None, "second")?;
    equal(store.jobs(&mine()).await?, Vec::new(), "jobs")
}

async fn new_questions_are_saved_with_their_jobs_beside_known_ones(
    store: Arc<dyn Store>,
) -> Outcome {
    let (known, new) = (asked(&*store, 1).await?, samples::question(2));
    let batch = [known, new.clone()];
    store
        .add_questions(&mine(), &batch, &[samples::job(1)])
        .await?;
    equal(saved(&*store, new.id).await?, Some(new), "the new one")?;
    equal(store.jobs(&mine()).await?.len(), 1, "jobs")
}

async fn another_learners_question_id_cannot_be_used(store: Arc<dyn Store>) -> Outcome {
    let (taken, fresh) = (asked(&*store, 1).await?, samples::question(2));
    let batch = [fresh.clone(), taken.clone()];
    let answer = store
        .add_questions(&other(), &batch, &[samples::job(1)])
        .await;
    refused(answer, &StoreError::Duplicate, "their id")?;
    let read = store.question(&other(), fresh.id).await?;
    equal(read, None, "the other question of the call")?;
    equal(store.jobs(&other()).await?, Vec::new(), "jobs")?;
    equal(saved(&*store, taken.id).await?, Some(taken), "mine")
}

async fn every_use_is_not_found(store: &dyn Store, id: QuestionId) -> Outcome {
    let missing = StoreError::NotFound;
    let scope = other();
    equal(store.question(&scope, id).await?, None, "question")?;
    let state = store.set_state(&scope, id, QuestionState::Rejected).await;
    refused(state, &missing, "set_state")?;
    refused(store.memory(&scope, id).await, &missing, "memory")?;
    refused(store.answers(&scope, id).await, &missing, "answers")?;
    let answer = samples::answer(1, id);
    let recorded = store.record_answer(&scope, &answer, Some(memory(5)?)).await;
    refused(recorded, &missing, "record_answer")
}

async fn another_learners_question_is_unknown(store: Arc<dyn Store>) -> Outcome {
    let question = asked(&*store, 1).await?;
    every_use_is_not_found(&*store, question.id).await?;
    let due = store.due(&other(), at(0), 10).await?;
    equal(due, Vec::new(), "their due questions")?;
    equal(store.memory(&mine(), question.id).await?, None, "memory")?;
    let log = store.answers(&mine(), question.id).await?;
    equal(log, Vec::new(), "answers")?;
    let read = saved(&*store, question.id).await?;
    equal(read, Some(question), "mine")
}

async fn an_unknown_question_is_not_found(store: Arc<dyn Store>) -> Outcome {
    let unknown = samples::question(1).id;
    every_use_is_not_found(&*store, unknown).await?;
    let known = samples::question(2);
    let answer = samples::answer(1, known.id);
    store.add_questions(&other(), &[known], &[]).await?;
    store.record_answer(&other(), &answer, None).await?;
    every_use_is_not_found(&*store, unknown).await
}

async fn set_state_changes_only_the_state(store: Arc<dyn Store>) -> Outcome {
    let question = asked(&*store, 1).await?;
    store
        .set_state(&mine(), question.id, QuestionState::Suspended)
        .await?;
    let read = saved(&*store, question.id).await?;
    equal(read, Some(suspended(&question)), "question")
}

fn of_book(number: u128, book: BookId, state: QuestionState) -> Question {
    Question {
        book: Some(book),
        state,
        ..samples::question(number)
    }
}

async fn a_books_questions_come_back_in_every_state_by_id(store: Arc<dyn Store>) -> Outcome {
    let book = samples::id(1);
    let saved = [
        of_book(4, book, QuestionState::Rejected),
        of_book(2, book, QuestionState::Active),
        of_book(3, book, QuestionState::Suspended),
        of_book(1, book, QuestionState::Draft),
    ];
    store.add_questions(&mine(), &saved, &[]).await?;
    let [fourth, second, third, first] = saved;
    let listed = store.questions(&mine(), book).await?;
    equal(listed, vec![first, second, third, fourth], "questions")
}

async fn only_the_questions_of_the_book_are_listed(store: Arc<dyn Store>) -> Outcome {
    let (book, another) = (samples::id(1), samples::id(2));
    let wanted = of_book(1, book, QuestionState::Active);
    let elsewhere = of_book(2, another, QuestionState::Active);
    let of_no_book = samples::question(3);
    let batch = [wanted.clone(), elsewhere, of_no_book];
    store.add_questions(&mine(), &batch, &[]).await?;
    let theirs = of_book(4, book, QuestionState::Active);
    store
        .add_questions(&other(), std::slice::from_ref(&theirs), &[])
        .await?;
    let listed = store.questions(&mine(), book).await?;
    equal(listed, vec![wanted], "mine")?;
    let listed = store.questions(&other(), book).await?;
    equal(listed, vec![theirs], "theirs")
}

async fn an_unknown_book_has_no_questions(store: Arc<dyn Store>) -> Outcome {
    add(&*store, &of_book(1, samples::id(1), QuestionState::Active)).await?;
    let listed = store.questions(&mine(), samples::id(2)).await?;
    equal(listed, Vec::new(), "questions")
}
