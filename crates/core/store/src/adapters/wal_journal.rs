// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Open stage 7: the write-ahead log with `synchronous = FULL`.

use rusqlite::{Connection, ErrorCode};

use crate::StoreError;

/// The journal mode the engine reports once the write-ahead log is on.
const WAL_MODE: &str = "wal";

/// Puts the file in WAL mode and sets `synchronous = FULL`, which is per connection and not
/// persisted, so it is set on every open.
///
/// # Errors
///
/// [`StoreError::Sqlite`] with the engine's error code alone, and with `ErrorCode::Unknown` when
/// the engine keeps a journal mode other than `wal`.
pub(crate) fn use_wal_with_synchronous_full(connection: &Connection) -> Result<(), StoreError> {
    let mode = connection
        .query_row("PRAGMA journal_mode = WAL", [], |row| {
            row.get::<_, String>(0)
        })
        .map_err(|error| StoreError::sqlite(&error))?;
    if mode != WAL_MODE {
        return Err(StoreError::Sqlite(ErrorCode::Unknown));
    }
    connection
        .execute_batch("PRAGMA synchronous = FULL")
        .map_err(|error| StoreError::sqlite(&error))
}
