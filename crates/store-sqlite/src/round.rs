use contract::{Scope, Timestamp};
use gateway_store::{Drawn, Part, Question, StoreError};
use rusqlite::{Connection, Row, params};
use serde_json::{Value, json};

use crate::record::{all, column, damaged, id, one, owner};
use crate::study::{due, find};

/// The rows of the chosen questions, each once. `?3` lists the whole books and
/// `?4` the spans of places, each with whether only questions of kept marks
/// count. The joins are `CROSS` so that each span searches
/// the index of places and no query goes through all questions.
pub const PICKED: &str = "WITH
    wholes (book, marked) AS (SELECT unhex(value ->> 0), value ->> 1 FROM json_each(?3)),
    spans (book, from_page, from_start, to_page, to_start, marked) AS (
        SELECT unhex(value ->> 0), value ->> 1, value ->> 2, value ->> 3, value ->> 4,
            value ->> 5
        FROM json_each(?4)
    ),
    kept (mark) AS (
        SELECT id FROM marks WHERE tenant = ?1 AND learner = ?2 AND state = 'kept'
    ),
    picked (place) AS (
        SELECT q.rowid FROM wholes CROSS JOIN questions q
            ON q.tenant = ?1 AND q.learner = ?2 AND q.book = wholes.book
            AND (NOT wholes.marked OR q.mark IN (SELECT mark FROM kept))
        UNION
        SELECT q.rowid FROM spans CROSS JOIN questions q
            ON q.tenant = ?1 AND q.learner = ?2 AND q.book = spans.book
            AND (q.quote_page, q.quote_start) >= (spans.from_page, spans.from_start)
            AND (q.quote_page, q.quote_start) < (spans.to_page, spans.to_start)
            AND (NOT spans.marked OR q.mark IN (SELECT mark FROM kept))
    )";

/// The ids of the first `?6` of `PICKED` in the order of a round at `?5`,
/// each row with how many of them are active and how many of those are due. It
/// gives one row at least, so that a limit of 0 has the counts too.
const FIRST: &str = "SELECT q.id AS id,
        count(*) OVER () AS total,
        count(*) FILTER (WHERE q.due IS NULL OR q.due <= ?5) OVER () AS due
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
    LIMIT max(?6, 1)";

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
    let values = params![tenant, learner, wholes, spans, now.as_millis(), limit];
    let found = all(connection, &format!("{PICKED} {FIRST}"), values, |row| {
        Ok((id(row, "id")?, counted(row)?))
    })?;
    let (total, due) = found.first().map_or((0, 0), |&(_, counts)| counts);
    let most = usize::try_from(limit).unwrap_or(usize::MAX);
    let ids = found.into_iter().take(most).map(|(id, _)| id);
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
    let count = one(connection, ALL_DUE, values, counted)?;
    let (total, waiting) = count.ok_or_else(|| damaged("a count"))?;
    Ok(Drawn {
        questions: due(connection, scope, now, limit)?,
        total,
        due: waiting,
    })
}

fn counted(row: &Row<'_>) -> Result<(u32, u32), StoreError> {
    Ok((column(row, "total")?, column(row, "due")?))
}

/// The whole books and the spans as the JSON that `PICKED` reads.
fn lists(chosen: &[Part]) -> (String, String) {
    let mut wholes: Vec<Value> = Vec::new();
    let mut spans: Vec<Value> = Vec::new();
    for part in chosen {
        let book = part.book.uuid().simple().to_string();
        let Some(of_book) = &part.spans else {
            wholes.push(json!([book, part.marked]));
            continue;
        };
        spans.extend(of_book.iter().map(|span| {
            let (page, start) = span.to.map_or((PAST_THE_END, 0), |to| {
                (u64::from(to.page.get()), to.character)
            });
            let from = span.from;
            json!([
                book,
                from.page.get(),
                from.character,
                page,
                start,
                part.marked
            ])
        }));
    }
    (
        Value::from(wholes).to_string(),
        Value::from(spans).to_string(),
    )
}
