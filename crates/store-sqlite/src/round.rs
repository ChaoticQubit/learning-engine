use contract::{Scope, Timestamp};
use gateway_store::{Drawn, Part, Question, StoreError};
use rusqlite::{Connection, Row, params};
use serde_json::{Value, json};

use crate::record::{all, column, damaged, id, one, owner};
use crate::study::{due, find};

/// The rows of the chosen questions, each once. `?3` lists the whole books and
/// `?4` the spans of places. The joins are `CROSS` so that each span searches
/// the index of places and no query goes through all questions.
pub const PICKED: &str = "WITH
    wholes (book) AS (SELECT unhex(value) FROM json_each(?3)),
    spans (book, from_page, from_start, to_page, to_start) AS (
        SELECT unhex(value ->> 0), value ->> 1, value ->> 2, value ->> 3, value ->> 4
        FROM json_each(?4)
    ),
    picked (place) AS (
        SELECT q.rowid FROM wholes CROSS JOIN questions q
            ON q.tenant = ?1 AND q.learner = ?2 AND q.book = wholes.book
        UNION
        SELECT q.rowid FROM spans CROSS JOIN questions q
            ON q.tenant = ?1 AND q.learner = ?2 AND q.book = spans.book
            AND (q.quote_page, q.quote_start) >= (spans.from_page, spans.from_start)
            AND (q.quote_page, q.quote_start) < (spans.to_page, spans.to_start)
    )";

/// How many of `PICKED` are active and how many of those are due at `?5`.
const COUNT: &str = "SELECT count(*) AS total,
        count(*) FILTER (WHERE q.due IS NULL OR q.due <= ?5) AS due
    FROM picked CROSS JOIN questions q ON q.rowid = picked.place
    WHERE q.state = 'active'";

/// The ids of the first `?6` of `PICKED` in the order of a round at `?5`.
const FIRST: &str = "SELECT q.id AS id
    FROM picked CROSS JOIN questions q ON q.rowid = picked.place
    WHERE q.state = 'active'
    ORDER BY
        coalesce(q.due > ?5, 0),
        q.due IS NULL,
        CASE WHEN q.due > ?5 THEN (
            SELECT CASE WHEN q.due > max(a.at)
                THEN CAST(?5 - max(a.at) AS REAL) / (q.due - max(a.at)) END
            FROM answers a
            WHERE a.tenant = ?1 AND a.learner = ?2 AND a.question = q.id
                AND a.grade <> 'unsure'
        ) END DESC,
        q.due, q.id
    LIMIT ?6";

/// What is due in all of the learner's questions.
const ALL_DUE: &str = "SELECT count(*) AS total, count(*) AS due FROM questions
    WHERE tenant = ?1 AND learner = ?2 AND state = 'active'
    AND (due IS NULL OR due <= ?3)";

/// No page of a book is this far.
const PAST_THE_END: u64 = 1 << 32;

pub(crate) fn draw(
    connection: &Connection,
    scope: &Scope,
    chosen: &[Part],
    now: Timestamp,
    limit: u32,
) -> Result<Drawn, StoreError> {
    if chosen.is_empty() {
        return everything_due(connection, scope, now, limit);
    }
    let (tenant, learner) = owner(scope);
    let (wholes, spans) = lists(chosen);
    let now = now.as_millis();
    let values = params![tenant, learner, wholes, spans, now];
    let (total, due) = counts(connection, &format!("{PICKED} {COUNT}"), values)?;
    let values = params![tenant, learner, wholes, spans, now, limit];
    let first = format!("{PICKED} {FIRST}");
    let ids = all(connection, &first, values, |row| id(row, "id"))?;
    let mut questions: Vec<Question> = Vec::with_capacity(ids.len());
    for id in ids {
        let found = find(connection, scope, id)?;
        questions.push(found.ok_or_else(|| damaged("a question of a round"))?);
    }
    Ok(Drawn {
        questions,
        total,
        due,
    })
}

fn everything_due(
    connection: &Connection,
    scope: &Scope,
    now: Timestamp,
    limit: u32,
) -> Result<Drawn, StoreError> {
    let (tenant, learner) = owner(scope);
    let values = params![tenant, learner, now.as_millis()];
    let (total, waiting) = counts(connection, ALL_DUE, values)?;
    Ok(Drawn {
        questions: due(connection, scope, now, limit)?,
        total,
        due: waiting,
    })
}

fn counts(
    connection: &Connection,
    sql: &str,
    values: impl rusqlite::Params,
) -> Result<(u32, u32), StoreError> {
    let read = |row: &Row<'_>| Ok((column(row, "total")?, column(row, "due")?));
    one(connection, sql, values, read)?.ok_or_else(|| damaged("a count"))
}

/// The whole books and the spans as the JSON that `PICKED` reads.
fn lists(chosen: &[Part]) -> (String, String) {
    let mut wholes: Vec<Value> = Vec::new();
    let mut spans: Vec<Value> = Vec::new();
    for part in chosen {
        let book = part.book.uuid().simple().to_string();
        let Some(of_book) = &part.spans else {
            wholes.push(json!(book));
            continue;
        };
        spans.extend(of_book.iter().map(|span| {
            let (page, start) = span.to.map_or((PAST_THE_END, 0), |to| {
                (u64::from(to.page.get()), to.character)
            });
            let from = span.from;
            json!([book, from.page.get(), from.character, page, start])
        }));
    }
    (
        Value::from(wholes).to_string(),
        Value::from(spans).to_string(),
    )
}
