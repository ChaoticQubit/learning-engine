use async_trait::async_trait;
use contract::{BookId, HighlightId, Memory, QuestionId, Scope, Timestamp};
use gateway_store::{
    Answer, Drawn, NewJob, Part, PlacedQuestion, Question, QuestionState, StoreError, StudyStore,
};
use rusqlite::{Connection, Row, params};

use crate::SqliteStore;
use crate::answer_rows::{already_answered, answer_from, insert_answer};
use crate::book_marks;
use crate::jobs::add_jobs;
use crate::open::{READ, WRITE};
use crate::places;
use crate::record::{
    all, blob, column, damaged, exists, id, json, known, name, named, of_learner, optional_id,
    owner, parsed, require, run,
};
use crate::round;

/// The questions of `due` that have a memory, the most overdue first.
pub const DUE_REMEMBERED: &str = "SELECT * FROM questions
    WHERE tenant = ?1 AND learner = ?2 AND state = 'active' AND due <= ?3
    ORDER BY due, id LIMIT ?4";

/// The questions of `due` that have no memory yet.
pub const DUE_NEW: &str = "SELECT * FROM questions
    WHERE tenant = ?1 AND learner = ?2 AND state = 'active' AND due IS NULL
    ORDER BY id LIMIT ?3";

/// The questions of one book.
pub const OF_BOOK: &str = "SELECT * FROM questions
    WHERE tenant = ?1 AND learner = ?2 AND book = ?3
    ORDER BY id";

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

    async fn tie_mark(
        &self,
        scope: &Scope,
        question: QuestionId,
        mark: HighlightId,
    ) -> Result<bool, StoreError> {
        self.step(WRITE, |connection| tie(connection, scope, question, mark))
    }

    async fn questions(&self, scope: &Scope, book: BookId) -> Result<Vec<Question>, StoreError> {
        let (tenant, learner) = owner(scope);
        let values = params![tenant, learner, blob(book)];
        self.step(READ, |connection| {
            all(connection, OF_BOOK, values, question_from)
        })
    }

    async fn question_places(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<PlacedQuestion>, StoreError> {
        self.step(READ, |connection| places::of_book(connection, scope, book))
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

    async fn round(
        &self,
        scope: &Scope,
        chosen: &[Part],
        now: Timestamp,
        limit: u32,
    ) -> Result<Drawn, StoreError> {
        self.step(READ, |connection| {
            round::draw(connection, scope, chosen, now, limit)
        })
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

pub(crate) fn find(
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

fn tie(
    connection: &Connection,
    scope: &Scope,
    question: QuestionId,
    mark: HighlightId,
) -> Result<bool, StoreError> {
    let Some(old) = find(connection, scope, question)?.filter(|old| old.mark.is_none()) else {
        return Ok(false);
    };
    let named = Question {
        mark: Some(mark),
        ..old
    };
    match book_marks::named_by(connection, scope, &named) {
        Err(StoreError::NotFound) => return Ok(false),
        other => other?,
    }
    let sql = "UPDATE questions SET mark = ?4
               WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
    let (tenant, learner) = owner(scope);
    let values = params![tenant, learner, blob(question), blob(mark)];
    run(connection, sql, values).map(|_| true)
}

/// Saves a question that is not known yet, and says whether it did.
fn insert_new(connection: &Connection, scope: &Scope, new: &Question) -> Result<bool, StoreError> {
    if already_asked(connection, scope, new)? {
        return Ok(false);
    }
    book_marks::named_by(connection, scope, new)?;
    let (tenant, learner) = owner(scope);
    let sql = "INSERT INTO questions
               (id, tenant, learner, book, format, content, origin, quotes, state,
                quote_page, quote_start, mark)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)";
    let place = new.place();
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
        place.map(|place| place.page.get()),
        place.map(|place| place.character),
        new.mark.map(blob),
    ];
    run(connection, sql, values).map(|_| true)
}

pub(crate) fn due(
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
        mark: optional_id(row, "mark")?,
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
