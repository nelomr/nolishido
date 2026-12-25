// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A `log::Log` that keeps every line, installed once at `Trace` so no level is filtered out.

use std::sync::{Mutex, PoisonError};

use log::{LevelFilter, Log, Metadata, Record, SetLoggerError};

/// Every line logged since [`install`], in order.
static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Keeps the target and the message of every record it is given.
struct CapturingLogger;

impl Log for CapturingLogger {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &Record<'_>) {
        LINES
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(format!("{}: {}", record.target(), record.args()));
    }

    fn flush(&self) {}
}

/// Installs the capturing logger as the logger of the process, at `Trace`.
pub fn install() -> Result<(), SetLoggerError> {
    log::set_logger(&CapturingLogger)?;
    log::set_max_level(LevelFilter::Trace);
    Ok(())
}

/// The lines captured so far.
pub fn lines() -> Vec<String> {
    LINES.lock().unwrap_or_else(PoisonError::into_inner).clone()
}
