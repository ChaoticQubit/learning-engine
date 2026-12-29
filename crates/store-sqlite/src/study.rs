use async_trait::async_trait;
use contract::{Memory, QuestionId, Scope, Timestamp};
use gateway_store::{Answer, NewJob, Question, QuestionState, StoreError, StudyStore};
use rusqlite::{Connection, Row, params};

use crate::SqliteStore;
use crate::jobs::add_jobs;
use crate::open::{READ, WRITE};
use crate::record::{
    all, blob, column, damaged, exists, id, json, known, name, named, of_learner, optional_id,
    owner, parsed, require, run,
};

/// The questions of `due` that have a memory, the most overdue first.
pub const DUE_REMEMBERED: &str = "SELECT * FROM questions
    WHERE tenant = ?1 AND learner = ?2 AND state = 'active' AND due <= ?3
    ORDER BY due, id LIMIT ?4";

/// The questions of `due` that have no memory yet.
pub const DUE_NEW: &str = "SELECT * FROM questions
    WHERE tenant = ?1 AND learner = ?2 AND state = 'active' AND due IS NULL
    ORDER BY id LIMIT ?3";

#[async_trait]
impl StudyStore for SqliteStore {
    async fn add_questions(
        &self,
        scope: &Scope,
        questions: &[Question],
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        self.step(WRITE, |connection| {
            let mut changed = false;
            for new in questions {
                changed |= insert_new(connection, scope, new)?;
            }
            if changed {
                add_jobs(connection, scope, announce)?;
            }
            Ok(())
        })
    }

    async fn question(
        &self,
        scope: &Scope,
        id: QuestionId,
    ) -> Result<Option<Question>, StoreError> {
        self.step(READ, |connection| find(connection, scope, id))
    }

    async fn set_state(
        &self,
        scope: &Scope,
        id: QuestionId,
        state: QuestionState,
    ) -> Result<(), StoreError> {
        let sql = "UPDATE questions SET state = ?4
                   WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
        let (tenant, learner) = owner(scope);
        let values = params![tenant, learner, blob(id), name(&state)?];
        let changed = self.step(WRITE, |connection| run(connection, sql, values))?;
        require(changed > 0, StoreError::NotFound)
    }

    async fn due(
        &self,
        scope: &Scope,
        now: Timestamp,
        limit: u32,
    ) -> Result<Vec<Question>, StoreError> {
        self.step(READ, |connection| due(connection, scope, now, limit))
    }

    async fn memory(
        &self,
        scope: &Scope,
        question: QuestionId,
    ) -> Result<Option<Memory>, StoreError> {
        let sql = "SELECT stability, difficulty, due FROM questions
                   WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
        self.step(READ, |connection| {
            of_learner(connection, sql, scope, blob(question), memory_from)
        })?
        .ok_or(StoreError::NotFound)
    }

    async fn record_answer(
        &self,
        scope: &Scope,
        answer: &Answer,
        memory: Option<Memory>,
    ) -> Result<(), StoreError> {
        self.step(WRITE, |connection| {
            asked(connection, scope, answer.question)?;
            if already_answered(connection, scope, answer)? {
                return Ok(());
            }
            insert_answer(connection, scope, answer)?;
            memory.map_or(Ok(()), |memory| {
                remember(connection, scope, answer.question, memory)
            })
        })
    }

    async fn answers(
        &self,
        scope: &Scope,
        question: QuestionId,
    ) -> Result<Vec<Answer>, StoreError> {
        let sql = "SELECT * FROM answers WHERE tenant = ?1 AND learner = ?2 AND question = ?3
                   ORDER BY at, id";
        let (tenant, learner) = owner(scope);
        let values = params![tenant, learner, blob(question)];
        self.step(READ, |connection| {
            asked(connection, scope, question)?;
            all(connection, sql, values, answer_from)
        })
    }
}

/// `NotFound` unless the learner has the question.
fn asked(connection: &Connection, scope: &Scope, id: QuestionId) -> Result<(), StoreError> {
    let sql = "SELECT 1 FROM questions WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
    let (tenant, learner) = owner(scope);
    let found = exists(connection, sql, params![tenant, learner, blob(id)])?;
    require(found, StoreError::NotFound)
}

fn find(
    connection: &Connection,
    scope: &Scope,
    id: QuestionId,
) -> Result<Option<Question>, StoreError> {
    let sql = "SELECT * FROM questions WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
    of_learner(connection, sql, scope, blob(id), question_from)
}

fn already_asked(
    connection: &Connection,
    scope: &Scope,
    new: &Question,
) -> Result<bool, StoreError> {
    let taken = "SELECT 1 FROM questions WHERE id = ?1";
    known(connection, taken, blob(new.id), || {
        let restated = find(connection, scope, new.id)?.map(|old| Question {
            state: new.state,
            ..old
        });
        Ok(restated.as_ref() == Some(new))
    })
}

/// Saves a question that is not known yet, and says whether it did.
fn insert_new(connection: &Connection, scope: &Scope, new: &Question) -> Result<bool, StoreError> {
    if already_asked(connection, scope, new)? {
        return Ok(false);
    }
    let sql = "INSERT INTO questions
               (id, tenant, learner, book, format, content, origin, quotes, state)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)";
    let (tenant, learner) = owner(scope);
    let values = params![
        blob(new.id),
        tenant,
        learner,
        new.book.map(blob),
        new.format,
        new.content,
        name(&new.origin)?,
        json(&new.quotes)?,
        name(&new.state)?,
    ];
    run(connection, sql, values).map(|_| true)
}

fn due(
    connection: &Connection,
    scope: &Scope,
    now: Timestamp,
    limit: u32,
) -> Result<Vec<Question>, StoreError> {
    let (tenant, learner) = owner(scope);
    let values = params![tenant, learner, now.as_millis(), limit];
    let mut waiting = all(connection, DUE_REMEMBERED, values, question_from)?;
    let found = u32::try_from(waiting.len()).map_err(|_| damaged("the number of rows"))?;
    let values = params![tenant, learner, limit.saturating_sub(found)];
    waiting.extend(all(connection, DUE_NEW, values, question_from)?);
    Ok(waiting)
}

fn already_answered(
    connection: &Connection,
    scope: &Scope,
    answer: &Answer,
) -> Result<bool, StoreError> {
    let taken = "SELECT 1 FROM answers WHERE id = ?1";
    known(connection, taken, blob(answer.id), || {
        let sql = "SELECT * FROM answers WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
        let old = of_learner(connection, sql, scope, blob(answer.id), answer_from)?;
        Ok(old.as_ref() == Some(answer))
    })
}

fn insert_answer(
    connection: &Connection,
    scope: &Scope,
    answer: &Answer,
) -> Result<(), StoreError> {
    let sql = "INSERT INTO answers
               (id, tenant, learner, question, concept, reply, grade, grader, taken_ms, at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)";
    let (tenant, learner) = owner(scope);
    let values = params![
        blob(answer.id),
        tenant,
        learner,
        blob(answer.question),
        answer.concept.map(blob),
        answer.reply,
        name(&answer.grade)?,
        name(&answer.grader)?,
        answer.taken_ms,
        answer.at.as_millis(),
    ];
    run(connection, sql, values).map(drop)
}

fn remember(
    connection: &Connection,
    scope: &Scope,
    question: QuestionId,
    memory: Memory,
) -> Result<(), StoreError> {
    let sql = "UPDATE questions SET stability = ?4, difficulty = ?5, due = ?6
               WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
    let (tenant, learner) = owner(scope);
    let values = params![
        tenant,
        learner,
        blob(question),
        memory.stability(),
        memory.difficulty(),
        memory.due().as_millis(),
    ];
    run(connection, sql, values).map(drop)
}

fn question_from(row: &Row<'_>) -> Result<Question, StoreError> {
    Ok(Question {
        id: id(row, "id")?,
        book: optional_id(row, "book")?,
        format: column(row, "format")?,
        content: column(row, "content")?,
        origin: named(row, "origin")?,
        quotes: parsed(row, "quotes")?,
        state: named(row, "state")?,
    })
}

fn answer_from(row: &Row<'_>) -> Result<Answer, StoreError> {
    Ok(Answer {
        id: id(row, "id")?,
        question: id(row, "question")?,
        concept: optional_id(row, "concept")?,
        reply: column(row, "reply")?,
        grade: named(row, "grade")?,
        grader: named(row, "grader")?,
        taken_ms: column(row, "taken_ms")?,
        at: Timestamp::from_millis(column(row, "at")?),
    })
}

fn memory_from(row: &Row<'_>) -> Result<Option<Memory>, StoreError> {
    let stored: (Option<f64>, Option<f64>, Option<i64>) = (
        column(row, "stability")?,
        column(row, "difficulty")?,
        column(row, "due")?,
    );
    match stored {
        (None, None, None) => Ok(None),
        (Some(stability), Some(difficulty), Some(due)) => {
            Memory::new(stability, difficulty, Timestamp::from_millis(due))
                .map(Some)
                .map_err(|_| damaged("a memory"))
        }
        _ => Err(damaged("a memory")),
    }
}
