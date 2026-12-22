// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;

use nolishido_trust::{ApiHost, FullPackId, ModuleId, PublisherId, Review, Version};

use super::Manifest;

/// A pack that passed every install check; built only by `install`.
#[derive(Debug)]
pub struct InstalledPack {
    full_id: FullPackId,
    sha256: [u8; 32],
    review: Review,
    manifest: Manifest,
}

impl InstalledPack {
    pub(crate) fn new(
        full_id: FullPackId,
        sha256: [u8; 32],
        review: Review,
        manifest: Manifest,
    ) -> Self {
        Self {
            full_id,
            sha256,
            review,
            manifest,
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
        self.manifest.version()
    }

    /// The publisher the manifest names.
    #[must_use]
    pub fn publisher(&self) -> &PublisherId {
        self.manifest.publisher()
    }

    /// The SHA-256 of the installed envelope.
    #[must_use]
    pub fn sha256(&self) -> [u8; 32] {
        self.sha256
    }

    /// The review status of the installed version.
    #[must_use]
    pub fn review(&self) -> Review {
        self.review
    }

    /// The manifest's API hosts, empty when the manifest names none.
    #[must_use]
    pub fn api_hosts(&self) -> &BTreeSet<ApiHost> {
        self.manifest.api_hosts()
    }

    /// The manifest's required modules, empty when the manifest names none.
    #[must_use]
    pub fn modules(&self) -> &BTreeSet<ModuleId> {
        self.manifest.modules()
    }
}
