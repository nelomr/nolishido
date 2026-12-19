// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A fake `SeenVersions` (CLAUDE.md section 6, "in-memory fakes for ports"; copied from the trust
//! tests, G5) whose record cannot be read: scenario "Unavailable seen versions refuse the pack".

use nolishido_trust::{SeenVersions, SeenVersionsUnavailable, Version, VersionedItem};

/// A seen-versions store whose `highest` always fails; `record` is never expected to be reached.
pub struct UnreadableSeenVersions;

impl SeenVersions for UnreadableSeenVersions {
    fn highest(&self, _item: &VersionedItem) -> Result<Option<Version>, SeenVersionsUnavailable> {
        Err(SeenVersionsUnavailable)
    }

    fn record(
        &self,
        _item: &VersionedItem,
        _version: Version,
    ) -> Result<(), SeenVersionsUnavailable> {
        Ok(())
    }
}
