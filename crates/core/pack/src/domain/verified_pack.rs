// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{KeyId, PackId, PublisherId, Version};

use super::Manifest;

/// A pack whose signature, payload type and manifest were verified; built only by
/// verifying its envelope.
#[derive(Debug)]
pub struct VerifiedPack {
    manifest: Manifest,
    signing_keys: Vec<KeyId>,
}

impl VerifiedPack {
    pub(crate) fn new(manifest: Manifest, signing_keys: Vec<KeyId>) -> Self {
        Self {
            manifest,
            signing_keys,
        }
    }

    /// The manifest's bare pack id.
    #[must_use]
    pub fn id(&self) -> &PackId {
        self.manifest.id()
    }

    /// The manifest's bare publisher id.
    #[must_use]
    pub fn publisher(&self) -> &PublisherId {
        self.manifest.publisher()
    }

    /// The manifest's pack version.
    #[must_use]
    pub fn version(&self) -> Version {
        self.manifest.version()
    }

    /// The distinct keys of the publisher that signed the pack.
    pub(crate) fn signing_keys(&self) -> &[KeyId] {
        &self.signing_keys
    }

    /// The verified manifest.
    pub(crate) fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// The verified manifest, taken out of the pack.
    pub(crate) fn into_manifest(self) -> Manifest {
        self.manifest
    }
}
