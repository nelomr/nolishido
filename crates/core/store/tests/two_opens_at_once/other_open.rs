// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Another open of the same file, at a chosen point of an open: after its first migration and before the
//! next one, where the store logs "migration 1 applied". The logger runs in the thread that opens, so the
//! other open always gets there in that gap, without a wait.
//!
//! Nothing can stop an open in the middle of a migration, so the step of the other one is written by hand
//! on its own connection: the same transaction, held for a moment before it is committed.

use std::cell::RefCell;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use log::{LevelFilter, Log, Metadata, Record};
use nolishido_store::{StoreConnection, rusqlite};

/// How long the other open holds its transaction while the first one goes on. No assertion needs it to be
/// longer or shorter: it only has to be far below the 5 seconds that the store waits for a lock.
const HELD_FOR: Duration = Duration::from_millis(200);

type CommittedStep = JoinHandle<rusqlite::Result<()>>;

thread_local! {
    /// The connection of the other open and the SQL of its step, until the first migration is applied.
    static WAITING: RefCell<Option<(StoreConnection, &'static str)>> = const { RefCell::new(None) };
    /// The step of the other open, once it has begun.
    static BEGUN: RefCell<Option<CommittedStep>> = const { RefCell::new(None) };
}

struct AfterTheFirstMigration;

impl Log for AfterTheFirstMigration {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        if record.args().to_string() == "migration 1 applied"
            && let Some((other, step)) = WAITING.take()
        {
            BEGUN.set(Some(begin(other, step)));
        }
    }

    fn flush(&self) {}
}

/// Runs `step` in a transaction of `other`, which has the write lock when this returns, and commits it
/// from another thread after [`HELD_FOR`].
fn begin(other: StoreConnection, step: &'static str) -> CommittedStep {
    let begun = other
        .connection()
        .execute_batch(&format!("BEGIN IMMEDIATE; {step}"));
    thread::spawn(move || {
        begun?;
        thread::sleep(HELD_FOR);
        other.connection().execute_batch("COMMIT")
    })
}

/// From now on, when an open of this thread has applied its first migration, `other` runs `step`.
pub fn runs_after_the_first_migration(other: StoreConnection, step: &'static str) {
    WAITING.set(Some((other, step)));
    // The other test of this binary may have set the same logger already.
    let _ = log::set_logger(&AfterTheFirstMigration);
    log::set_max_level(LevelFilter::Debug);
}

/// Waits for the end of the step of the other open: whether it has begun, and is committed.
pub fn is_committed() -> bool {
    BEGUN
        .take()
        .is_some_and(|step| matches!(step.join(), Ok(Ok(()))))
}
