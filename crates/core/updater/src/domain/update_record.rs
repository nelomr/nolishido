// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::Timestamp;

/// The time of the last confirmed check, or the start of the count before the first one, and the
/// release manifest envelope of the newest release verified, which may come from a later check. It
/// is public for the fuzz target of its format: an app does not need it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct UpdateRecord {
    confirmed_at: Timestamp,
    release_manifest: Option<Vec<u8>>,
}

impl UpdateRecord {
    /// The record of a check confirmed at `confirmed_at`, with the envelope `release_manifest`.
    pub(crate) fn new(confirmed_at: Timestamp, release_manifest: Option<Vec<u8>>) -> Self {
        Self {
            confirmed_at,
            release_manifest,
        }
    }

    /// This record with `manifest` as the newest release verified; the time stays.
    pub(crate) fn with_manifest(&self, manifest: Vec<u8>) -> Self {
        Self::new(self.confirmed_at, Some(manifest))
    }

    /// This record with `now` as the last confirmed check; the manifest stays.
    pub(crate) fn confirmed(&self, now: Timestamp) -> Self {
        Self::new(now, self.release_manifest.clone())
    }

    /// The time of the last confirmed check or, before the first one, the start of the count.
    #[must_use]
    pub fn confirmed_at(&self) -> Timestamp {
        self.confirmed_at
    }

    /// The release manifest envelope of the newest release verified, `None` when there is none.
    #[must_use]
    pub fn release_manifest(&self) -> Option<&[u8]> {
        self.release_manifest.as_deref()
    }
}
