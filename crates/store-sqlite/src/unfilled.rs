use contract::Scope;
use gateway_store::{StoreError, Unfilled};
use rusqlite::Connection;

use crate::record::{all, column, id};

pub(crate) fn waiting(connection: &Connection) -> Result<Vec<Unfilled>, StoreError> {
    let sql = "SELECT id, tenant, learner, labels_read, outline_read FROM books
               WHERE labels_read = 0 OR outline_read = 0";
    all(connection, sql, [], |row| {
        let labels_read: bool = column(row, "labels_read")?;
        let outline_read: bool = column(row, "outline_read")?;
        Ok(Unfilled {
            scope: Scope {
                tenant: id(row, "tenant")?,
                learner: id(row, "learner")?,
            },
            book: id(row, "id")?,
            labels: !labels_read,
            sections: !outline_read,
        })
    })
}
