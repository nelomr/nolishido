// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A logger that keeps the warnings of each thread apart, so a test reads only its own while other
//! tests run.

use std::cell::RefCell;
use std::sync::Once;

use log::{Level, LevelFilter, Log, Metadata, Record};

thread_local! {
    static WARNINGS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Installs the logger, which a process takes only once.
static INSTALLATION: Once = Once::new();

struct WarningRecorder;

impl Log for WarningRecorder {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.level() == Level::Warn
    }

    fn log(&self, record: &Record<'_>) {
        if self.enabled(record.metadata()) {
            let warning = record.args().to_string();
            // A thread that is ending keeps none, and no test reads it.
            let _ = WARNINGS.try_with(|warnings| warnings.borrow_mut().push(warning));
        }
    }

    fn flush(&self) {}
}

/// The text of the warnings that `action` logs from the thread of the caller, in order.
pub(super) fn warnings_of(action: impl FnOnce()) -> Vec<String> {
    INSTALLATION.call_once(|| {
        log::set_logger(&WarningRecorder).expect("no other logger in the process");
        log::set_max_level(LevelFilter::Warn);
    });
    WARNINGS.take();
    action();
    WARNINGS.take()
}
