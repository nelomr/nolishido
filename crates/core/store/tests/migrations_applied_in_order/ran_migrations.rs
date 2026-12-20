// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Three migrations that record their runs as rows of a `ran` table, and the reads of what they
//! left behind through a store connection. Each read returns a value (never panics), so a scenario
//! compares it with `assert_eq!`.

use nolishido_store::{Migration, StoreConnection};

/// Three migrations; each leaves one row in `ran` holding its position.
pub const MIGRATIONS: &[Migration] = &[
    Migration {
        sql: "CREATE TABLE ran (position INTEGER NOT NULL); INSERT INTO ran VALUES (1);",
    },
    Migration {
        sql: "INSERT INTO ran VALUES (2);",
    },
    Migration {
        sql: "INSERT INTO ran VALUES (3);",
    },
];

/// `PRAGMA user_version` of the connection, or the read error text.
pub fn user_version(opened: &StoreConnection) -> Result<i64, String> {
    opened
        .connection()
        .query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
        .map_err(|error| error.to_string())
}

/// The positions in `ran`, in the order they were inserted, or the read error text.
pub fn ran_positions(opened: &StoreConnection) -> Result<Vec<i64>, String> {
    opened
        .connection()
        .prepare("SELECT position FROM ran ORDER BY rowid")
        .and_then(|mut statement| {
            statement
                .query_map([], |row| row.get::<_, i64>(0))
                .and_then(Iterator::collect)
        })
        .map_err(|error| error.to_string())
}
