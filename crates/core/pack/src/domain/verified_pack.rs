// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{ApiHost, KeyId, ModuleId, PackId, PublisherId, Version};

use super::{Catalog, Manifest};

/// The manifest of an envelope whose signature and payload type were verified, with its catalog and the
/// keys that signed it. It says nothing of the bytes that it came from.
#[derive(Debug)]
pub(crate) struct VerifiedManifest {
    manifest: Manifest,
    catalog: Catalog,
    signing_keys: Vec<KeyId>,
}

impl VerifiedManifest {
    pub(crate) fn new(manifest: Manifest, catalog: Catalog, signing_keys: Vec<KeyId>) -> Self {
        Self {
            manifest,
            catalog,
            signing_keys,
        }
    }

    /// The manifest.
    pub(crate) fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// The manifest, taken out.
    pub(crate) fn into_manifest(self) -> Manifest {
        self.manifest
    }

    /// The distinct keys of the publisher that signed the envelope.
    pub(crate) fn signing_keys(&self) -> &[KeyId] {
        &self.signing_keys
    }
}

/// A pack whose signature, payload type and manifest were verified; built only by
/// verifying its envelope.
#[derive(Debug)]
pub struct VerifiedPack {
    verified: VerifiedManifest,
    /// The SHA-256 of the signed bytes that the pack was loaded from.
    sha256: [u8; 32],
}

impl VerifiedPack {
    /// The pack of `verified`, loaded from signed bytes whose SHA-256 is `sha256`.
    pub(crate) fn new(verified: VerifiedManifest, sha256: [u8; 32]) -> Self {
        Self { verified, sha256 }
    }

    /// The manifest's bare pack id.
    #[must_use]
    pub fn id(&self) -> &PackId {
        self.verified.manifest.id()
    }

    /// The manifest's bare publisher id.
    #[must_use]
    pub fn publisher(&self) -> &PublisherId {
        self.verified.manifest.publisher()
    }

    /// The manifest's pack version.
    #[must_use]
    pub fn version(&self) -> Version {
        self.verified.manifest.version()
    }

    /// The API host of the pack: the only host its requests may go to.
    #[must_use]
    pub fn api_host(&self) -> &ApiHost {
        self.verified.manifest.api_host()
    }

    /// The catalog of the pack, as it was checked with the pack.
    #[must_use]
    pub fn catalog(&self) -> &Catalog {
        &self.verified.catalog
    }

    /// The name of the pack in `language`, one that the catalog declares, spelled as it spells it;
    /// nothing in another one.
    #[must_use]
    pub fn name(&self, language: &str) -> Option<&str> {
        self.verified.manifest.name(language)
    }

    /// The legal text of the pack in `language`, one that the catalog declares, spelled as it spells it;
    /// nothing in another one.
    #[must_use]
    pub fn legal_text(&self, language: &str) -> Option<&str> {
        self.verified.manifest.legal_text(language)
    }

    /// The modules the pack requires, each once, in alphabetical order.
    pub fn required_modules(&self) -> impl Iterator<Item = &ModuleId> {
        self.verified.manifest.modules().iter()
    }

    /// Whether `other` was loaded from the same signed bytes. The same content signed again is another pack.
    #[must_use]
    pub fn is_same_as(&self, other: &VerifiedPack) -> bool {
        self.sha256 == other.sha256
    }
}
