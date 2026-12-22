// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A `SeenVersions` in memory that shows its whole content, so a version written under any item is
//! seen.

use std::cell::RefCell;
use std::collections::HashMap;

use nolishido_trust::{SeenVersions, SeenVersionsUnavailable, Version, VersionedItem};

/// A store that keeps the highest version recorded for each item.
#[derive(Default)]
pub struct RecordingSeenVersions(RefCell<HashMap<VersionedItem, Version>>);

impl RecordingSeenVersions {
    /// Every item recorded, as its debug text, with its version, in the order of the texts.
    pub fn content(&self) -> Vec<(String, Version)> {
        let mut content: Vec<_> = self
            .0
            .borrow()
            .iter()
            .map(|(item, version)| (format!("{item:?}"), *version))
            .collect();
        content.sort();
        content
    }
}

impl SeenVersions for RecordingSeenVersions {
    fn highest(&self, item: &VersionedItem) -> Result<Option<Version>, SeenVersionsUnavailable> {
        Ok(self.0.borrow().get(item).copied())
    }

    fn record(
        &self,
        item: &VersionedItem,
        version: Version,
    ) -> Result<(), SeenVersionsUnavailable> {
        let mut versions = self.0.borrow_mut();
        let highest = versions.entry(item.clone()).or_insert(version);
        *highest = (*highest).max(version);
        Ok(())
    }
}
