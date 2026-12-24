// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Open stage 12, the last: applies the pending schema migrations in order, one transaction each.

use log::debug;
use rusqlite::{Connection, ErrorCode, Transaction, TransactionBehavior};

use crate::StoreError;
use crate::domain::Migration;

/// Applies every migration whose position is above the file's `user_version`, in order. Each step
/// runs its SQL and records its position as `user_version` in one transaction. With nothing pending it
/// takes no write lock.
///
/// # Errors
///
/// [`StoreError::Sqlite`] with the engine's error code alone when `user_version` cannot be read, or when
/// the write lock is not free in time (`ErrorCode::DatabaseBusy`), and with `ErrorCode::Unknown` when
/// `user_version` is negative; [`StoreError::NewerSchema`] when it is above the module's last migration,
/// before any write; [`StoreError::Migration`] with the position of a step that failed, which is rolled
/// back.
pub(crate) fn apply_migrations(
    connection: &mut Connection,
    migrations: &'static [Migration],
) -> Result<(), StoreError> {
    let applied = read_user_version(connection)?;
    refuse_newer_schema(applied, migrations)?;
    for (migration, position) in migrations.iter().zip(1_u32..) {
        if position > applied {
            apply_step(connection, migrations, migration, position)?;
        }
    }
    Ok(())
}

/// Refuses a file whose `user_version` is above the position of the module's last migration.
fn refuse_newer_schema(applied: u32, migrations: &'static [Migration]) -> Result<(), StoreError> {
    let last_position = migrations
        .iter()
        .zip(1_u32..)
        .last()
        .map_or(0, |(_, position)| position);
    if applied > last_position {
        return Err(StoreError::NewerSchema);
    }
    Ok(())
}

/// Reads `PRAGMA user_version` once, as the unsigned number of migrations already applied.
fn read_user_version(connection: &Connection) -> Result<u32, StoreError> {
    connection
        .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
        .map_err(|error| match error {
            rusqlite::Error::IntegralValueOutOfRange(..) => StoreError::Sqlite(ErrorCode::Unknown),
            _ => StoreError::sqlite(&error),
        })
}

/// Runs one migration and records its position in a single transaction; the transaction is
/// dropped, and so rolled back, on any error.
///
/// Another open of the same file can have applied it since the version was read. So the transaction takes
/// the write lock first, and the version is read again under it: a step that is already applied is left
/// out, and a schema that is now newer is refused.
fn apply_step(
    connection: &mut Connection,
    migrations: &'static [Migration],
    migration: &Migration,
    position: u32,
) -> Result<(), StoreError> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|error| StoreError::sqlite(&error))?;
    let applied = read_user_version(&transaction)?;
    refuse_newer_schema(applied, migrations)?;
    if position <= applied {
        return Ok(());
    }
    run_step(transaction, migration, position).map_err(|_| StoreError::Migration { position })?;
    debug!("migration {position} applied");
    Ok(())
}

/// The step's transaction: SQL, `user_version`, commit.
fn run_step(
    transaction: Transaction<'_>,
    migration: &Migration,
    position: u32,
) -> rusqlite::Result<()> {
    transaction.execute_batch(migration.sql)?;
    transaction.pragma_update(None, "user_version", position)?;
    transaction.commit()
}
