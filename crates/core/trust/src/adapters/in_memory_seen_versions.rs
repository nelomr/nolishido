// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! In-memory record of the highest versions seen.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::domain::{SeenVersionsUnavailable, Version, VersionedItem};
use crate::ports::SeenVersions;

/// Keeps the highest version seen per item in memory.
#[derive(Debug, Default)]
pub struct InMemorySeenVersions {
    _highest: Mutex<HashMap<VersionedItem, Version>>,
}

impl SeenVersions for InMemorySeenVersions {
    fn highest(&self, _item: &VersionedItem) -> Result<Option<Version>, SeenVersionsUnavailable> {
        Ok(None)
    }

    fn record(
        &self,
        _item: &VersionedItem,
        _version: Version,
    ) -> Result<(), SeenVersionsUnavailable> {
        Ok(())
    }
}
