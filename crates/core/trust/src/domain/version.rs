// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// A metadata or pack version; root rotation needs exactly N+1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Version(u64);

impl Version {
    /// Wraps `version` as given; no range check (floors are checked against the embedded minimums).
    #[must_use]
    pub fn new(version: u64) -> Self {
        Self(version)
    }

    /// The version number.
    #[must_use]
    pub fn get(self) -> u64 {
        self.0
    }

    /// Whether this version is exactly `previous` plus one; nothing follows the largest version.
    pub(crate) fn follows(self, previous: Version) -> bool {
        previous.0.checked_add(1) == Some(self.0)
    }
}
