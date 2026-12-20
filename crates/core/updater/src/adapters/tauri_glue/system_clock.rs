// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::time::{SystemTime, UNIX_EPOCH};

use nolishido_trust::{Clock, Timestamp};

/// One reading of the system clock, in seconds since the Unix epoch, taken at the start of a check
/// and used for every expiry that check judges.
pub(super) struct SystemClock {
    now: Timestamp,
}

impl SystemClock {
    /// The system clock read now, `None` when it reads before the Unix epoch: a check that cannot
    /// tell the time judges nothing and is aborted.
    pub(super) fn read() -> Option<Self> {
        let elapsed = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
        Some(Self {
            now: Timestamp::new(elapsed.as_secs()),
        })
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        self.now
    }
}
