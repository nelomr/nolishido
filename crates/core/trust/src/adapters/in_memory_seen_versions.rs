// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! In-memory record of the highest versions seen.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::domain::{SeenVersionsUnavailable, Version, VersionedItem};
use crate::ports::SeenVersions;

/// Keeps the highest version seen per item in memory; the gate records only versions at or above the
/// floor, so `record` is a plain insert.
#[derive(Debug, Default)]
pub struct InMemorySeenVersions {
    highest: Mutex<HashMap<VersionedItem, Version>>,
}

impl SeenVersions for InMemorySeenVersions {
    fn highest(&self, item: &VersionedItem) -> Result<Option<Version>, SeenVersionsUnavailable> {
        let highest = self.highest.lock().map_err(|_| SeenVersionsUnavailable)?;
        Ok(highest.get(item).copied())
    }

    fn record(
        &self,
        item: &VersionedItem,
        version: Version,
    ) -> Result<(), SeenVersionsUnavailable> {
        let mut highest = self.highest.lock().map_err(|_| SeenVersionsUnavailable)?;
        highest.insert(item.clone(), version);
        Ok(())
    }
}
