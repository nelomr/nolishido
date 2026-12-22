// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A fake `SeenVersions` that keeps its first write and then cannot be written until it is told to
//! work.

use std::cell::Cell;

use nolishido_trust::{
    InMemorySeenVersions, SeenVersions, SeenVersionsUnavailable, Version, VersionedItem,
};

/// What the store does with the next write.
#[derive(Clone, Copy)]
enum NextWrite {
    KeptAndTheLast,
    Refused,
    Kept,
}

/// A seen-versions store cut after its first write.
pub struct SeenVersionsCutAfterAWrite {
    kept: InMemorySeenVersions,
    next_write: Cell<NextWrite>,
}

impl SeenVersionsCutAfterAWrite {
    /// An empty store that will keep one write.
    pub fn new() -> Self {
        Self {
            kept: InMemorySeenVersions::default(),
            next_write: Cell::new(NextWrite::KeptAndTheLast),
        }
    }

    /// Makes the store keep every write from now on.
    pub fn work_again(&self) {
        self.next_write.set(NextWrite::Kept);
    }
}

impl SeenVersions for SeenVersionsCutAfterAWrite {
    fn highest(&self, item: &VersionedItem) -> Result<Option<Version>, SeenVersionsUnavailable> {
        self.kept.highest(item)
    }

    fn record(
        &self,
        item: &VersionedItem,
        version: Version,
    ) -> Result<(), SeenVersionsUnavailable> {
        match self.next_write.get() {
            NextWrite::Refused => return Err(SeenVersionsUnavailable),
            NextWrite::KeptAndTheLast => self.next_write.set(NextWrite::Refused),
            NextWrite::Kept => {}
        }
        self.kept.record(item, version)
    }
}
