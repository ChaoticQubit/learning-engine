use contract::{Id, Scope};
use gateway_store::StoreError;
use rusqlite::types::FromSql;
use rusqlite::{Connection, ErrorCode, OptionalExtension, Params, Row, params};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use uuid::Uuid;

/// The reason comes from SQLite, which never puts a bound value into it.
pub(crate) fn failed(error: rusqlite::Error) -> StoreError {
    let code = error.sqlite_error_code();
    let why = error.to_string();
    match code {
        Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => StoreError::Corrupt(why),
        _ => StoreError::Unavailable(why),
    }
}

/// Says where a value does not parse, never what it holds.
pub(crate) fn damaged(place: &str) -> StoreError {
    StoreError::Corrupt(format!("{place} does not parse"))
}

pub(crate) fn column<T: FromSql>(row: &Row<'_>, place: &str) -> Result<T, StoreError> {
    row.get(place).map_err(|_| damaged(place))
}

pub(crate) fn id<T>(row: &Row<'_>, place: &str) -> Result<Id<T>, StoreError> {
    column(row, place).map(|bytes| Id::from_uuid(Uuid::from_bytes(bytes)))
}

pub(crate) fn optional_id<T>(row: &Row<'_>, place: &str) -> Result<Option<Id<T>>, StoreError> {
    let bytes: Option<[u8; 16]> = column(row, place)?;
    Ok(bytes.map(|bytes| Id::from_uuid(Uuid::from_bytes(bytes))))
}

/// Refuses the call with `refusal` unless `holds`.
pub(crate) fn require(holds: bool, refusal: StoreError) -> Result<(), StoreError> {
    holds.then_some(()).ok_or(refusal)
}

pub(crate) fn blob<T>(id: Id<T>) -> [u8; 16] {
    id.uuid().into_bytes()
}

/// The two values that every query of one learner names first.
pub(crate) fn owner(scope: &Scope) -> ([u8; 16], [u8; 16]) {
    (blob(scope.tenant), blob(scope.learner))
}

/// The JSON text of a value, as a column holds it.
pub(crate) fn json<T: Serialize>(value: &T) -> Result<String, StoreError> {
    serde_json::to_string(value).map_err(|_| damaged("a value to save"))
}

pub(crate) fn parsed<T: DeserializeOwned>(row: &Row<'_>, place: &str) -> Result<T, StoreError> {
    let text: String = column(row, place)?;
    serde_json::from_str(&text).map_err(|_| damaged(place))
}

/// An enum without data, as the text that stands for it in JSON.
pub(crate) fn name<T: Serialize>(value: &T) -> Result<String, StoreError> {
    match serde_json::to_value(value) {
        Ok(Value::String(name)) => Ok(name),
        _ => Err(damaged("a name to save")),
    }
}

pub(crate) fn named<T: DeserializeOwned>(row: &Row<'_>, place: &str) -> Result<T, StoreError> {
    let text = Value::String(column(row, place)?);
    serde_json::from_value(text).map_err(|_| damaged(place))
}

/// Runs a statement and says how many rows it changed.
pub(crate) fn run(
    connection: &Connection,
    sql: &str,
    values: impl Params,
) -> Result<usize, StoreError> {
    connection.execute(sql, values).map_err(failed)
}

/// The first row of a query, read by `read`.
pub(crate) fn one<T>(
    connection: &Connection,
    sql: &str,
    values: impl Params,
    read: impl FnOnce(&Row<'_>) -> Result<T, StoreError>,
) -> Result<Option<T>, StoreError> {
    let found = connection.query_row(sql, values, |row| Ok(read(row)));
    found.optional().map_err(failed)?.transpose()
}

/// Every row of a query, in its order.
pub(crate) fn all<T>(
    connection: &Connection,
    sql: &str,
    values: impl Params,
    read: impl Fn(&Row<'_>) -> Result<T, StoreError>,
) -> Result<Vec<T>, StoreError> {
    let mut statement = connection.prepare(sql).map_err(failed)?;
    let mut rows = statement.query(values).map_err(failed)?;
    let mut found = Vec::new();
    while let Some(row) = rows.next().map_err(failed)? {
        found.push(read(row)?);
    }
    Ok(found)
}

/// The row the learner has under `id`, asked for by tenant, learner and id.
pub(crate) fn of_learner<T>(
    connection: &Connection,
    sql: &str,
    scope: &Scope,
    id: [u8; 16],
    read: impl FnOnce(&Row<'_>) -> Result<T, StoreError>,
) -> Result<Option<T>, StoreError> {
    let (tenant, learner) = owner(scope);
    one(connection, sql, params![tenant, learner, id], read)
}

pub(crate) fn exists(
    connection: &Connection,
    sql: &str,
    values: impl Params,
) -> Result<bool, StoreError> {
    one(connection, sql, values, |_| Ok(())).map(|found| found.is_some())
}

/// Whether the learner already saved this under its id. `taken` asks whether
/// anyone has the id, and `Duplicate` is its holding something else.
pub(crate) fn known(
    connection: &Connection,
    taken: &str,
    id: [u8; 16],
    same: impl FnOnce() -> Result<bool, StoreError>,
) -> Result<bool, StoreError> {
    if !exists(connection, taken, [id])? {
        return Ok(false);
    }
    if same()? {
        return Ok(true);
    }
    Err(StoreError::Duplicate)
}
