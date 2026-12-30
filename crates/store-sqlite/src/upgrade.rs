use gateway_store::StoreError;
use rusqlite::{Connection, TransactionBehavior};

use crate::record::{column, damaged, failed, one};

/// The steps from an empty file to the tables of this app, one for each
/// version.
const STEPS: [&str; 7] = [
    include_str!("schema.sql"),
    "CREATE INDEX questions_of_book ON questions (tenant, learner, book, id);",
    "CREATE TABLE files (
        tenant BLOB NOT NULL,
        learner BLOB NOT NULL,
        hash BLOB NOT NULL,
        bytes BLOB NOT NULL,
        PRIMARY KEY (tenant, learner, hash)
    ) STRICT;",
    "ALTER TABLE pages ADD COLUMN label TEXT;
    ALTER TABLE books ADD COLUMN labels_read INTEGER NOT NULL DEFAULT 0;",
    "ALTER TABLE answers ADD COLUMN ruling TEXT;
    ALTER TABLE answers ADD COLUMN reason TEXT;",
    include_str!("sections.sql"),
    include_str!("marks.sql"),
];

/// The mark of this app in the header of its files. It never changes.
const APPLICATION: i32 = 0x5B7A_19C4;

/// Whose file it is, its version and whether it has tables, read in one step.
const STAMP: &str = "SELECT application_id, user_version,
    EXISTS (SELECT 1 FROM sqlite_schema) AS filled
    FROM pragma_application_id, pragma_user_version";

/// How many steps the file has, or `TooNew` when it has more than this app
/// knows. Refuses a file that has neither our mark nor is empty.
pub(crate) fn known_version(connection: &Connection) -> Result<usize, StoreError> {
    let stamp = one(connection, STAMP, [], |row| {
        let application: i32 = column(row, "application_id")?;
        let found: u32 = column(row, "user_version")?;
        Ok((application, found, column(row, "filled")?))
    })?;
    let (application, found, filled) = stamp.ok_or_else(|| damaged("the version"))?;
    let empty = (application, found, filled) == (0, 0, false);
    if application != APPLICATION && !empty {
        let why = "the file belongs to another program".to_owned();
        return Err(StoreError::Unavailable(why));
    }
    let known = u32::try_from(STEPS.len()).map_err(|_| damaged("the version"))?;
    if found > known {
        return Err(StoreError::TooNew { found, known });
    }
    usize::try_from(found).map_err(|_| damaged("the version"))
}

/// Runs the steps the file is missing, all of them or none. The version is
/// read again inside, as another program may have run them meanwhile.
pub(crate) fn upgrade(connection: &mut Connection) -> Result<(), StoreError> {
    if known_version(connection)? == STEPS.len() {
        return Ok(());
    }
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(failed)?;
    let done = known_version(&transaction)?;
    transaction
        .pragma_update(None, "application_id", APPLICATION)
        .map_err(failed)?;
    for (version, step) in (1_u32..).zip(STEPS).skip(done) {
        transaction.execute_batch(step).map_err(failed)?;
        transaction
            .pragma_update(None, "user_version", version)
            .map_err(failed)?;
    }
    transaction.commit().map_err(failed)
}
