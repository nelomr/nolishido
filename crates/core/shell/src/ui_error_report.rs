// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a window may write to the log of an error it did not expect: the entry, and how many.

use std::sync::atomic::{AtomicU32, Ordering};

#[cfg(test)]
mod tests;

const LONGEST_NAME: usize = 64;
const LONGEST_SOURCE: usize = 32;
const LONGEST_PLACE: usize = 128;
const REPORTS_OF_A_RUN: u32 = 100;

/// The entry of the log: always one line of ASCII.
pub fn log_entry(name: &str, source: &str, at: &str) -> String {
    format!(
        "ui error name={} source={} at={}",
        value_or_unknown(name, LONGEST_NAME),
        value_or_unknown(source, LONGEST_SOURCE),
        value_or_unknown(at, LONGEST_PLACE)
    )
}

/// The value as it came, or `unknown` if it is empty, too long or has a character it cannot have.
fn value_or_unknown(value: &str, longest: usize) -> &str {
    let has_a_length = (1..=longest).contains(&value.len());
    if has_a_length && value.bytes().all(may_be_written) {
        value
    } else {
        "unknown"
    }
}

fn may_be_written(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"._-:$".contains(&byte)
}

/// How many reports one run of the app may write.
pub struct ReportAllowance(AtomicU32);

/// The place of a report among those of one run of the app.
#[derive(Debug, PartialEq, Eq)]
pub enum ReportTurn {
    /// It is written.
    Within,
    /// It is written, and it is the last one.
    Last,
    /// It is not written.
    Over,
}

impl ReportAllowance {
    /// An allowance of which nothing is used.
    pub const fn new() -> Self {
        Self(AtomicU32::new(0))
    }

    /// Takes the turn of one more report. The count stops at the limit, so it never starts again.
    pub fn take(&self) -> ReportTurn {
        let used_before = self
            .0
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                (used < REPORTS_OF_A_RUN).then(|| used + 1)
            });
        match used_before {
            Ok(used) if used + 1 == REPORTS_OF_A_RUN => ReportTurn::Last,
            Ok(_) => ReportTurn::Within,
            Err(_) => ReportTurn::Over,
        }
    }
}
