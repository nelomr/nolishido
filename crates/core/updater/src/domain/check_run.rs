// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! When the next check of a run starts, and when the user is told that none is confirmed.

use std::time::Duration;

use nolishido_trust::Timestamp;

#[cfg(test)]
mod tests;

/// The wait after a confirmed check, and the most that is added to it.
const CHECK_PERIOD: Duration = Duration::from_hours(24);
const CHECK_SPREAD: Duration = Duration::from_hours(1);

/// The wait after a failed check, and the most that is added to it.
const RETRY_PERIOD: Duration = Duration::from_hours(1);
const RETRY_SPREAD: Duration = Duration::from_mins(15);

/// The whole days without a confirmed check, and the checks failed in a row in this run, from which
/// the user is told.
const NOTICE_DAYS: u64 = 14;
const NOTICE_FAILURES: u32 = 2;

const SECONDS_PER_DAY: u64 = 86_400;

/// What the checks have given since the last confirmed one, in this run.
#[derive(Debug, Default)]
pub(crate) struct CheckRun {
    failures: u32,
    told: bool,
}

/// The base wait, the most that is added to it, and the days to tell the user, if any.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct NextCheck {
    wait: Duration,
    spread: Duration,
    pub(crate) notice: Option<u64>,
}

impl CheckRun {
    /// What follows a confirmed check: the failures start again, and a later silence is told too.
    pub(crate) fn after_confirmed(&mut self) -> NextCheck {
        *self = Self::default();
        NextCheck {
            wait: CHECK_PERIOD,
            spread: CHECK_SPREAD,
            notice: None,
        }
    }

    /// What follows a failed check at `now`, with the last confirmed one at `confirmed_at`; `None`
    /// is a clock that cannot be read, or no record, and tells nothing.
    pub(crate) fn after_failed(
        &mut self,
        now: Option<Timestamp>,
        confirmed_at: Option<Timestamp>,
    ) -> NextCheck {
        self.failures = self.failures.saturating_add(1);
        let notice = now
            .zip(confirmed_at)
            .filter(|_| !self.told)
            .and_then(|(now, confirmed_at)| days_to_tell(now, confirmed_at, self.failures));
        self.told |= notice.is_some();
        NextCheck {
            wait: RETRY_PERIOD,
            spread: RETRY_SPREAD,
            notice,
        }
    }
}

impl NextCheck {
    /// The time to sleep: the wait plus `random` seconds modulo the spread, the spread included.
    pub(crate) fn sleep(&self, random: u64) -> Duration {
        self.wait + Duration::from_secs(random % (self.spread.as_secs() + 1))
    }
}

/// The whole days without a confirmed check, once both limits are reached; a `confirmed_at` after
/// `now` is zero days.
fn days_to_tell(now: Timestamp, confirmed_at: Timestamp, failures: u32) -> Option<u64> {
    let days = now.get().saturating_sub(confirmed_at.get()) / SECONDS_PER_DAY;
    (days >= NOTICE_DAYS && failures >= NOTICE_FAILURES).then_some(days)
}
