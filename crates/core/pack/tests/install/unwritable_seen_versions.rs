// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A fake `SeenVersions` (CLAUDE.md section 6, "in-memory fakes for ports"; copied from the trust
//! tests, G5) that holds no version and cannot be written: scenario "Unavailable seen versions
//! refuse the pack".

use nolishido_trust::{SeenVersions, SeenVersionsUnavailable, Version, VersionedItem};

/// A seen-versions store whose `highest` finds no version and whose `record` always fails.
pub struct UnwritableSeenVersions;

impl SeenVersions for UnwritableSeenVersions {
    fn highest(&self, _item: &VersionedItem) -> Result<Option<Version>, SeenVersionsUnavailable> {
        Ok(None)
    }

    fn record(
        &self,
        _item: &VersionedItem,
        _version: Version,
    ) -> Result<(), SeenVersionsUnavailable> {
        Err(SeenVersionsUnavailable)
    }
}
