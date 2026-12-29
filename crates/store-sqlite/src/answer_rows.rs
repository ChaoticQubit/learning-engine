use contract::{Reading, Scope, Timestamp};
use gateway_store::{Answer, StoreError};
use rusqlite::{Connection, Row, params};

use crate::record::{blob, column, id, known, name, named, of_learner, optional_id, owner, run};

pub(crate) fn already_answered(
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

pub(crate) fn insert_answer(
    connection: &Connection,
    scope: &Scope,
    answer: &Answer,
) -> Result<(), StoreError> {
    let sql = "INSERT INTO answers
               (id, tenant, learner, question, concept, reply, grade, grader, taken_ms, at,
                ruling, reason)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)";
    let (tenant, learner) = owner(scope);
    let ruling = answer.reading.as_ref().map(|reading| reading.ruling);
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
        ruling.map(|ruling| name(&ruling)).transpose()?,
        answer.reading.as_ref().map(|reading| &reading.reason),
    ];
    run(connection, sql, values).map(drop)
}

pub(crate) fn answer_from(row: &Row<'_>) -> Result<Answer, StoreError> {
    Ok(Answer {
        id: id(row, "id")?,
        question: id(row, "question")?,
        concept: optional_id(row, "concept")?,
        reply: column(row, "reply")?,
        grade: named(row, "grade")?,
        grader: named(row, "grader")?,
        taken_ms: column(row, "taken_ms")?,
        at: Timestamp::from_millis(column(row, "at")?),
        reading: reading_from(row)?,
    })
}

/// `None` for a row no model wrote, also for every row of an older version.
fn reading_from(row: &Row<'_>) -> Result<Option<Reading>, StoreError> {
    let Some(reason) = column::<Option<String>>(row, "reason")? else {
        return Ok(None);
    };
    let ruling = named(row, "ruling")?;
    Ok(Some(Reading { ruling, reason }))
}
