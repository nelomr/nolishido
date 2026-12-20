// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A `log::Log` that keeps the target and the formatted message of every record, installed once at
//! `Trace` so no level is filtered out.

use std::sync::{Mutex, PoisonError};

use log::{LevelFilter, Log, Metadata, Record};

/// One captured log record.
pub struct Captured {
    pub target: String,
    pub message: String,
}

/// Every record logged since `install`, in order.
static RECORDS: Mutex<Vec<Captured>> = Mutex::new(Vec::new());

/// Keeps every record it is given.
struct CapturingLogger;

impl Log for CapturingLogger {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        RECORDS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Captured {
                target: record.target().to_owned(),
                message: record.args().to_string(),
            });
    }

    fn flush(&self) {}
}

/// Installs the capturing logger as the process logger at `Trace`.
pub fn install() -> Result<(), String> {
    log::set_logger(&CapturingLogger).map_err(|error| error.to_string())?;
    log::set_max_level(LevelFilter::Trace);
    Ok(())
}

/// The records captured so far.
pub fn captured() -> Vec<Captured> {
    RECORDS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .map(|record| Captured {
            target: record.target.clone(),
            message: record.message.clone(),
        })
        .collect()
}
