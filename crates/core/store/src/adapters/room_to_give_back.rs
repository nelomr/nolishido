// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Open stage 8: lets a new file give back the room of what is deleted from it.

use rusqlite::Connection;

use crate::StoreError;

/// Lets a new file give back the room of what is deleted from it.
///
/// Only a file with no pages takes it: SQLite fixes it with the first one. On a file that has it already, the
/// same statement would write to it, before its schema is checked.
///
/// # Errors
///
/// [`StoreError::Sqlite`] with the engine's error code alone.
pub(crate) fn let_new_file_give_room_back(connection: &Connection) -> Result<(), StoreError> {
    let pages = connection
        .query_row("PRAGMA page_count", [], |row| row.get::<_, i64>(0))
        .map_err(|error| StoreError::sqlite(&error))?;
    if pages == 0 {
        connection
            .execute_batch("PRAGMA auto_vacuum = INCREMENTAL")
            .map_err(|error| StoreError::sqlite(&error))?;
    }
    Ok(())
}
