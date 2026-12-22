// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Seconds since the Unix epoch, UTC. Metadata is expired when `expires_at <= clock.now()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Timestamp(u64);

impl Timestamp {
    /// Wraps `seconds` since the Unix epoch, UTC, as given.
    #[must_use]
    pub fn new(seconds: u64) -> Self {
        Self(seconds)
    }

    /// The seconds since the Unix epoch, UTC.
    #[must_use]
    pub fn get(self) -> u64 {
        self.0
    }
}
