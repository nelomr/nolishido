// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A fake `Clock` (CLAUDE.md section 6, "fake clock") whose current time is fixed, for the
//! acquisition of publishers lists under the trust roots of a build with the third-party root
//! switch.

// Only the third-party root scenarios acquire metadata in this test crate.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::{Clock, Timestamp};

/// A clock that always answers the same time.
pub struct FakeClock(Timestamp);

impl FakeClock {
    /// A clock fixed at `seconds` since the Unix epoch, UTC.
    pub fn at(seconds: u64) -> Self {
        Self(Timestamp::new(seconds))
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Timestamp {
        self.0
    }
}
