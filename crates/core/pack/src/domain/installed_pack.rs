// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;

use nolishido_trust::{ApiHost, FullPackId, ModuleId, Review, Version};

/// A pack that passed every install check; built only by `install`.
#[derive(Debug)]
pub struct InstalledPack {
    full_id: FullPackId,
    version: Version,
    review: Review,
    api_hosts: BTreeSet<ApiHost>,
    modules: BTreeSet<ModuleId>,
}

impl InstalledPack {
    pub(crate) fn new(
        full_id: FullPackId,
        version: Version,
        review: Review,
        api_hosts: BTreeSet<ApiHost>,
        modules: BTreeSet<ModuleId>,
    ) -> Self {
        Self {
            full_id,
            version,
            review,
            api_hosts,
            modules,
        }
    }

    /// The full pack id: the trust root id of the registry index plus the requested pack id.
    #[must_use]
    pub fn full_id(&self) -> &FullPackId {
        &self.full_id
    }

    /// The installed pack version.
    #[must_use]
    pub fn version(&self) -> Version {
        self.version
    }

    /// The review status of the installed version.
    #[must_use]
    pub fn review(&self) -> Review {
        self.review
    }

    /// The manifest's API hosts, empty when the manifest names none.
    #[must_use]
    pub fn api_hosts(&self) -> &BTreeSet<ApiHost> {
        &self.api_hosts
    }

    /// The manifest's required modules, empty when the manifest names none.
    #[must_use]
    pub fn modules(&self) -> &BTreeSet<ModuleId> {
        &self.modules
    }
}
