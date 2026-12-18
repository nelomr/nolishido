// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A fake `Clock` (CLAUDE.md section 6, "fake clock") that the test moves forward while an update
//! runs: scenario "Expiry is judged at the update start time".

use std::cell::Cell;

use nolishido_trust::{Clock, Timestamp};

/// A clock that answers the time it was last moved to.
pub struct MovingClock(Cell<Timestamp>);

impl MovingClock {
    /// A clock at `seconds` since the Unix epoch, UTC.
    pub fn at(seconds: u64) -> Self {
        Self(Cell::new(Timestamp::new(seconds)))
    }

    /// Moves the clock to `seconds` since the Unix epoch, UTC.
    pub fn move_to(&self, seconds: u64) {
        self.0.set(Timestamp::new(seconds));
    }
}

impl Clock for MovingClock {
    fn now(&self) -> Timestamp {
        self.0.get()
    }
}
