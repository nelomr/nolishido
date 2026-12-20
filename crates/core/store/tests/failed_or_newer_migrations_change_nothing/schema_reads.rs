// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Migration lists and reads for this area. Each read returns a value (never panics), so a scenario
//! compares it with `assert_eq!`.

use nolishido_store::{Migration, StoreConnection};

/// A migration that changes nothing, for reopening a file with no step pending.
const TRIVIAL: Migration = Migration { sql: "SELECT 1;" };

/// One trivial migration: a file at `user_version` 1 has no step pending.
pub const ONE_TRIVIAL: &[Migration] = &[TRIVIAL];

/// Four trivial migrations: a file at `user_version` 4 has no step pending.
pub const FOUR_TRIVIAL: &[Migration] = &[TRIVIAL, TRIVIAL, TRIVIAL, TRIVIAL];

/// `PRAGMA user_version` of the connection, or the read error text.
pub fn user_version(opened: &StoreConnection) -> Result<i64, String> {
    opened
        .connection()
        .query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
        .map_err(|error| error.to_string())
}

/// How many schema objects of the connection are named `name`, or the read error text.
pub fn objects_named(opened: &StoreConnection, name: &str) -> Result<i64, String> {
    opened
        .connection()
        .query_row(
            "SELECT count(*) FROM sqlite_schema WHERE name = ?1",
            [name],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|error| error.to_string())
}
