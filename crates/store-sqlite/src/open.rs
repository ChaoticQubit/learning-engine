use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use gateway_store::StoreError;
use rusqlite::config::DbConfig;
use rusqlite::{Connection, ErrorCode, OpenFlags, TransactionBehavior};

use crate::record::failed;
use crate::upgrade::{known_version, upgrade};

/// Reads that must see one state of the data.
pub(crate) const READ: TransactionBehavior = TransactionBehavior::Deferred;
/// A write, which holds the file from its first read on.
pub(crate) const WRITE: TransactionBehavior = TransactionBehavior::Immediate;

const BUSY: Duration = Duration::from_secs(5);
const RETRY: Duration = Duration::from_millis(5);

/// A database in one SQLite file. One lock around one connection makes each
/// call one step, and a call that panicked leaves the lock usable.
pub struct SqliteStore {
    connection: Mutex<Connection>,
}

/// What the connection of a store runs with, as SQLite reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub busy_timeout_ms: u32,
    pub journal_mode: String,
    pub synchronous: u32,
    pub fullfsync: bool,
    pub foreign_keys: bool,
}

impl SqliteStore {
    /// Opens the file, creating it and its tables when needed. A file of a
    /// newer app is `TooNew` and keeps every byte.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let mut connection = Connection::open_with_flags(path, flags).map_err(failed)?;
        prepare(&mut connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    /// Reads back the settings of the connection.
    pub fn settings(&self) -> Result<Settings, StoreError> {
        let connection = self.lock();
        let number = |sql: &str| {
            let found = connection.query_row(sql, [], |row| row.get::<_, u32>(0));
            found.map_err(failed)
        };
        let journal_mode = "PRAGMA journal_mode";
        let journal_mode = connection.query_row(journal_mode, [], |row| row.get(0));
        Ok(Settings {
            busy_timeout_ms: number("PRAGMA busy_timeout")?,
            journal_mode: journal_mode.map_err(failed)?,
            synchronous: number("PRAGMA synchronous")?,
            fullfsync: number("PRAGMA fullfsync")? != 0,
            foreign_keys: number("PRAGMA foreign_keys")? != 0,
        })
    }

    /// Runs one call in one transaction, `READ` or `WRITE`. It is kept only
    /// when the whole call succeeds.
    pub(crate) fn step<T>(
        &self,
        behavior: TransactionBehavior,
        call: impl FnOnce(&Connection) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        let mut connection = self.lock();
        let transaction = connection
            .transaction_with_behavior(behavior)
            .map_err(failed)?;
        let done = call(&transaction)?;
        transaction.commit().map_err(failed)?;
        Ok(done)
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// Looks at the version before anything can write, also the copy of a log into
/// the file that SQLite makes when the last connection closes.
fn prepare(connection: &mut Connection) -> Result<(), StoreError> {
    connection.busy_timeout(BUSY).map_err(failed)?;
    keep_log_on_close(connection, true)?;
    known_version(connection)?;
    keep_log_on_close(connection, false)?;
    write_ahead(connection)?;
    let settings = [
        ("synchronous", "FULL"),
        ("fullfsync", "ON"),
        ("foreign_keys", "ON"),
    ];
    for (name, value) in settings {
        connection
            .pragma_update(None, name, value)
            .map_err(failed)?;
    }
    upgrade(connection)
}

fn keep_log_on_close(connection: &Connection, keep: bool) -> Result<(), StoreError> {
    connection
        .set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, keep)
        .map(drop)
        .map_err(failed)
}

/// SQLite may answer busy here without waiting, when two connections change
/// the journal of one file at once, so this waits itself.
fn write_ahead(connection: &Connection) -> Result<(), StoreError> {
    let deadline = Instant::now() + BUSY;
    loop {
        let changed = connection
            .pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get::<_, String>(0));
        match changed {
            Ok(mode) if mode == "wal" => return Ok(()),
            Ok(mode) => {
                let why = format!("the journal mode stays {mode}");
                return Err(StoreError::Unavailable(why));
            }
            Err(error) if is_busy(&error) && Instant::now() < deadline => thread::sleep(RETRY),
            Err(error) => return Err(failed(error)),
        }
    }
}

fn is_busy(error: &rusqlite::Error) -> bool {
    error.sqlite_error_code() == Some(ErrorCode::DatabaseBusy)
}
