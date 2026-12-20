// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Open stage 6: verifies the key by reading the schema.

use rusqlite::{Connection, ErrorCode};

use crate::StoreError;

/// Reads `SELECT count(*) FROM sqlite_schema`, which fails when the key does not decrypt the file.
///
/// # Errors
///
/// [`StoreError::WrongKey`] when the engine answers `SQLITE_NOTADB` (a wrong key or not a database),
/// otherwise [`StoreError::Sqlite`] with the engine's error code alone.
pub(crate) fn verify_key(connection: &Connection) -> Result<(), StoreError> {
    connection
        .query_row("SELECT count(*) FROM sqlite_schema", [], |row| {
            row.get::<_, i64>(0)
        })
        .map(|_| ())
        .map_err(|error| match error.sqlite_error_code() {
            Some(ErrorCode::NotADatabase) => StoreError::WrongKey,
            _ => StoreError::sqlite(&error),
        })
}
