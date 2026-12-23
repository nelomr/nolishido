// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{ApiHost, KeyId, ModuleId, PackId, PublisherId, Version};

use super::{Catalog, Manifest};

/// A pack whose signature, payload type and manifest were verified; built only by
/// verifying its envelope.
#[derive(Debug)]
pub struct VerifiedPack {
    manifest: Manifest,
    catalog: Catalog,
    signing_keys: Vec<KeyId>,
}

impl VerifiedPack {
    pub(crate) fn new(manifest: Manifest, catalog: Catalog, signing_keys: Vec<KeyId>) -> Self {
        Self {
            manifest,
            catalog,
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

    /// The API host of the pack: the only host its requests may go to.
    #[must_use]
    pub fn api_host(&self) -> &ApiHost {
        self.manifest.api_host()
    }

    /// The catalog of the pack, as it was checked with the pack.
    #[must_use]
    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    /// The name of the pack in `language`, one that the catalog declares, spelled as it spells it;
    /// nothing in another one.
    #[must_use]
    pub fn name(&self, language: &str) -> Option<&str> {
        self.manifest.name(language)
    }

    /// The legal text of the pack in `language`, one that the catalog declares, spelled as it spells it;
    /// nothing in another one.
    #[must_use]
    pub fn legal_text(&self, language: &str) -> Option<&str> {
        self.manifest.legal_text(language)
    }

    /// The modules the pack requires, each once, in alphabetical order.
    pub fn required_modules(&self) -> impl Iterator<Item = &ModuleId> {
        self.manifest.modules().iter()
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
