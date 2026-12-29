use std::sync::Arc;

use contract::{Grade, Memory, QuestionId, Reading, Ruling};
use gateway_store::{Answer, Grader, QuestionState, Store, StoreError};

use super::case::{Case, Outcome, Why, at, cases, equal, memory, mine, other, refused};
use super::study::asked;
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        an_answer_saves_the_log_and_the_memory,
        memory_is_none_until_one_is_recorded,
        an_answer_without_a_memory_keeps_the_memory,
        an_old_answer_repeated_cannot_turn_memory_back,
        an_answer_id_with_other_content_is_a_duplicate,
        another_learners_answer_id_cannot_be_used,
        a_question_in_any_state_takes_an_answer,
        answers_are_listed_by_time_then_id,
        due_lists_only_active_questions,
        due_lists_the_oldest_due_first_and_then_new_questions_by_id,
        a_question_is_due_at_the_exact_moment,
        due_returns_no_more_than_the_limit,
        a_question_answered_only_unsure_counts_as_never_answered,
    ]
}

async fn record(
    store: &dyn Store,
    answer: &Answer,
    memory: Option<Memory>,
) -> Result<(), StoreError> {
    store.record_answer(&mine(), answer, memory).await
}

/// Checks the whole log of a question and its memory.
async fn remembers(
    store: &dyn Store,
    question: QuestionId,
    log: &[Answer],
    kept: Option<Memory>,
) -> Outcome {
    let answers = store.answers(&mine(), question).await?;
    equal(answers, log.to_vec(), "answers")?;
    let memory = store.memory(&mine(), question).await?;
    equal(memory, kept, "memory")
}

async fn an_answer_saves_the_log_and_the_memory(store: Arc<dyn Store>) -> Outcome {
    let question = asked(&*store, 1).await?;
    let answer = Answer {
        concept: Some(samples::id(4)),
        grade: Grade::Again,
        grader: Grader::Model,
        reading: Some(Reading {
            ruling: Ruling::Partly,
            reason: "You named one of the two.".to_owned(),
        }),
        ..samples::answer(1, question.id)
    };
    record(&*store, &answer, Some(memory(50)?)).await?;
    remembers(&*store, question.id, &[answer], Some(memory(50)?)).await
}

async fn memory_is_none_until_one_is_recorded(store: Arc<dyn Store>) -> Outcome {
    let question = asked(&*store, 1).await?;
    remembers(&*store, question.id, &[], None).await?;
    let answer = samples::answer(1, question.id);
    record(&*store, &answer, None).await?;
    remembers(&*store, question.id, &[answer], None).await
}

/// Records answers to question 1 in this order, each with a memory due then or
/// none, and checks that the log is answers 1 and 2 and the memory due `kept`.
async fn keeps(store: &dyn Store, records: &[(u64, Option<i64>)], kept: i64) -> Outcome {
    let question = asked(store, 1).await?;
    for &(number, due) in records {
        let answer = samples::answer(number, question.id);
        record(store, &answer, due.map(memory).transpose()?).await?;
    }
    let log = [1, 2].map(|number| samples::answer(number, question.id));
    remembers(store, question.id, &log, Some(memory(kept)?)).await
}

async fn an_answer_without_a_memory_keeps_the_memory(store: Arc<dyn Store>) -> Outcome {
    keeps(&*store, &[(1, Some(50)), (2, None)], 50).await
}

async fn an_old_answer_repeated_cannot_turn_memory_back(store: Arc<dyn Store>) -> Outcome {
    let records = [(1, Some(50)), (2, Some(90)), (1, Some(50)), (1, Some(70))];
    keeps(&*store, &records, 90).await
}

fn changed_answers(answer: &Answer, question: QuestionId) -> Vec<Answer> {
    let with = |change: fn(&mut Answer)| {
        let mut changed = answer.clone();
        change(&mut changed);
        changed
    };
    let moved = Answer {
        question,
        ..answer.clone()
    };
    vec![
        moved,
        with(|a| a.concept = Some(samples::id(4))),
        with(|a| a.reply = "other".to_owned()),
        with(|a| a.grade = Grade::Again),
        with(|a| a.grader = Grader::Learner),
        with(|a| a.taken_ms = 2),
        with(|a| a.at = at(77)),
        with(|a| {
            a.reading = Some(Reading {
                ruling: Ruling::Right,
                reason: "other".to_owned(),
            });
        }),
    ]
}

async fn an_answer_id_with_other_content_is_a_duplicate(store: Arc<dyn Store>) -> Outcome {
    let question = asked(&*store, 1).await?;
    let second = asked(&*store, 2).await?;
    let answer = samples::answer(1, question.id);
    record(&*store, &answer, Some(memory(50)?)).await?;
    for changed in changed_answers(&answer, second.id) {
        let recorded = record(&*store, &changed, Some(memory(90)?)).await;
        refused(recorded, &StoreError::Duplicate, "other content")?;
        remembers(&*store, second.id, &[], None).await?;
        let log = std::slice::from_ref(&answer);
        remembers(&*store, question.id, log, Some(memory(50)?)).await?;
    }
    Ok(())
}

async fn another_learners_answer_id_cannot_be_used(store: Arc<dyn Store>) -> Outcome {
    let question = asked(&*store, 1).await?;
    let theirs = samples::question(2);
    let batch = std::slice::from_ref(&theirs);
    store.add_questions(&other(), batch, &[]).await?;
    let answer = samples::answer(1, theirs.id);
    store.record_answer(&other(), &answer, None).await?;
    let stolen = samples::answer(1, question.id);
    let recorded = record(&*store, &stolen, Some(memory(50)?)).await;
    refused(recorded, &StoreError::Duplicate, "their id")?;
    remembers(&*store, question.id, &[], None).await?;
    let log = store.answers(&other(), theirs.id).await?;
    equal(log, vec![answer], "their answers")
}

async fn a_question_in_any_state_takes_an_answer(store: Arc<dyn Store>) -> Outcome {
    let question = asked(&*store, 1).await?;
    let states = [
        QuestionState::Draft,
        QuestionState::Active,
        QuestionState::Suspended,
        QuestionState::Rejected,
    ];
    let mut log = Vec::new();
    for (number, state) in (1..).zip(states) {
        store.set_state(&mine(), question.id, state).await?;
        let answer = samples::answer(number, question.id);
        record(&*store, &answer, None).await?;
        log.push(answer);
    }
    remembers(&*store, question.id, &log, None).await
}

async fn answers_are_listed_by_time_then_id(store: Arc<dyn Store>) -> Outcome {
    let question = asked(&*store, 1).await?;
    let timed = |number, time| Answer {
        at: at(time),
        ..samples::answer(number, question.id)
    };
    let (early, low, high) = (timed(3, 1), timed(1, 2), timed(2, 2));
    for answer in [&high, &early, &low] {
        record(&*store, answer, None).await?;
    }
    remembers(&*store, question.id, &[early, low, high], None).await
}

async fn due_ids(store: &dyn Store, now: i64, limit: u32) -> Result<Vec<QuestionId>, Why> {
    let due = store.due(&mine(), at(now), limit).await?;
    Ok(due.into_iter().map(|question| question.id).collect())
}

/// Adds the question and, when `due` is given, answers it with that memory.
async fn waiting(store: &dyn Store, number: u64, due: Option<i64>) -> Result<QuestionId, Why> {
    let question = asked(store, number.into()).await?;
    if let Some(due) = due {
        let answer = samples::answer(number, question.id);
        record(store, &answer, Some(memory(due)?)).await?;
    }
    Ok(question.id)
}

async fn due_lists_only_active_questions(store: Arc<dyn Store>) -> Outcome {
    let states = [
        QuestionState::Draft,
        QuestionState::Suspended,
        QuestionState::Rejected,
    ];
    let mut number = 0;
    for state in states {
        for due in [None, Some(0)] {
            number += 1;
            let id = waiting(&*store, number, due).await?;
            store.set_state(&mine(), id, state).await?;
        }
    }
    let active = waiting(&*store, 9, None).await?;
    equal(due_ids(&*store, 100, 10).await?, vec![active], "due")
}

async fn due_lists_the_oldest_due_first_and_then_new_questions_by_id(
    store: Arc<dyn Store>,
) -> Outcome {
    let new_high = waiting(&*store, 2, None).await?;
    let tied_high = waiting(&*store, 4, Some(20)).await?;
    let new_low = waiting(&*store, 1, None).await?;
    let tied_low = waiting(&*store, 3, Some(20)).await?;
    let oldest = waiting(&*store, 5, Some(10)).await?;
    waiting(&*store, 6, Some(101)).await?;
    let want = vec![oldest, tied_low, tied_high, new_low, new_high];
    equal(due_ids(&*store, 100, 10).await?, want, "due")
}

async fn a_question_is_due_at_the_exact_moment(store: Arc<dyn Store>) -> Outcome {
    let id = waiting(&*store, 1, Some(100)).await?;
    equal(due_ids(&*store, 99, 10).await?, Vec::new(), "before")?;
    equal(due_ids(&*store, 100, 10).await?, vec![id], "at the moment")
}

async fn due_returns_no_more_than_the_limit(store: Arc<dyn Store>) -> Outcome {
    let new = waiting(&*store, 1, None).await?;
    let answered = waiting(&*store, 2, Some(0)).await?;
    equal(due_ids(&*store, 0, 0).await?, Vec::new(), "limit 0")?;
    equal(due_ids(&*store, 0, 1).await?, vec![answered], "limit 1")?;
    equal(
        due_ids(&*store, 0, 2).await?,
        vec![answered, new],
        "limit 2",
    )
}

async fn a_question_answered_only_unsure_counts_as_never_answered(
    store: Arc<dyn Store>,
) -> Outcome {
    let unsure = waiting(&*store, 1, None).await?;
    let answered = waiting(&*store, 2, Some(0)).await?;
    let answer = Answer {
        grade: Grade::Unsure,
        ..samples::answer(1, unsure)
    };
    record(&*store, &answer, None).await?;
    equal(
        due_ids(&*store, 0, 10).await?,
        vec![answered, unsure],
        "due",
    )
}
