// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::HashMap;

use super::{
    AcquiredPublishersList, KeyId, PackId, Timestamp, TrustError, TrustRootId, VerifiedEnvelope,
    VerifiedRoot, Version, by_unique_id,
};
use crate::ports::Digest;

/// One pack of the registry index: its id, version, SHA-256 and size in bytes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PackEntry {
    id: PackId,
    version: Version,
    sha256: [u8; 32],
    size: u64,
}

impl PackEntry {
    pub(crate) fn new(id: PackId, version: Version, sha256: [u8; 32], size: u64) -> Self {
        Self {
            id,
            version,
            sha256,
            size,
        }
    }

    /// The pack id.
    #[must_use]
    pub fn id(&self) -> &PackId {
        &self.id
    }

    /// The pack version.
    #[must_use]
    pub fn version(&self) -> Version {
        self.version
    }

    /// The SHA-256 of the downloaded pack envelope.
    #[must_use]
    pub fn sha256(&self) -> [u8; 32] {
        self.sha256
    }

    /// The byte length of the downloaded pack envelope.
    #[must_use]
    pub fn size(&self) -> u64 {
        self.size
    }
}

/// The publishers list a registry index was made against: its version and the SHA-256 of its exact
/// signed payload bytes.
#[derive(Debug)]
pub(crate) struct PublishersListPin {
    version: Version,
    sha256: [u8; 32],
}

impl PublishersListPin {
    pub(crate) fn new(version: Version, sha256: [u8; 32]) -> Self {
        Self { version, sha256 }
    }

    /// Accepts `publishers_list` when it is the list this pin names: the same version, then the
    /// same SHA-256 of its exact signed payload bytes.
    ///
    /// # Errors
    ///
    /// [`TrustError::PinMismatch`] when the version or the SHA-256 differs, and
    /// [`TrustError::DigestUnavailable`] when `digest` cannot compute the SHA-256.
    pub(crate) fn check(
        &self,
        publishers_list: &AcquiredPublishersList,
        digest: &dyn Digest,
    ) -> Result<(), TrustError> {
        let publishers_list = publishers_list.verified();
        if self.version != publishers_list.version() {
            return Err(TrustError::PinMismatch);
        }
        let sha256 = digest
            .sha256(publishers_list.signed_payload())
            .map_err(|_| TrustError::DigestUnavailable)?;
        if sha256 == self.sha256 {
            Ok(())
        } else {
            Err(TrustError::PinMismatch)
        }
    }
}

/// The well-formed content of a verified envelope that carries a registry index, not yet checked
/// against the publishers list it pins.
#[derive(Debug)]
pub(crate) struct RegistryIndexContent {
    version: Version,
    expires_at: Timestamp,
    pin: PublishersListPin,
    packs: HashMap<PackId, PackEntry>,
}

impl RegistryIndexContent {
    /// The content pinning `pin` and listing `packs`.
    ///
    /// # Errors
    ///
    /// [`TrustError::Malformed`] with [`MalformedReason::Shape`](super::MalformedReason::Shape) when
    /// a pack id is listed more than once.
    pub(crate) fn new(
        version: Version,
        expires_at: Timestamp,
        pin: PublishersListPin,
        packs: Vec<PackEntry>,
    ) -> Result<Self, TrustError> {
        Ok(Self {
            version,
            expires_at,
            pin,
            packs: by_unique_id(packs, PackEntry::id)?,
        })
    }

    /// The verified index with this content, read from `signed`, which `root` accepted, when the
    /// acquired `publishers_list` is bound to the same trust root and the index pins it, whose
    /// SHA-256 `digest` computes.
    ///
    /// # Errors
    ///
    /// [`TrustError::RootMismatch`] when `publishers_list` is bound to another trust root,
    /// [`TrustError::PinMismatch`] when the index pins another publishers list version or hash,
    /// and [`TrustError::DigestUnavailable`] when the digest cannot be computed.
    pub(crate) fn pinning(
        self,
        signed: VerifiedEnvelope,
        root: &VerifiedRoot,
        publishers_list: &AcquiredPublishersList,
        digest: &dyn Digest,
    ) -> Result<VerifiedRegistryIndex, TrustError> {
        root.id().require_same(publishers_list.root_id())?;
        self.pin.check(publishers_list, digest)?;
        let (_, signing_keys) = signed.into_parts();
        Ok(VerifiedRegistryIndex {
            root: root.id().clone(),
            version: self.version,
            expires_at: self.expires_at,
            pin: self.pin,
            packs: self.packs,
            signing_keys,
        })
    }
}

/// A registry index signed by a threshold of the `registry` keys that pins the acquired publishers
/// list, whose pin it keeps, bound to the id of the trust root it was verified against; built only
/// by the verifier.
#[derive(Debug)]
pub struct VerifiedRegistryIndex {
    /// The id of the trust root this index was verified against.
    root: TrustRootId,
    version: Version,
    expires_at: Timestamp,
    pin: PublishersListPin,
    packs: HashMap<PackId, PackEntry>,
    /// The distinct `registry` keys that signed this index.
    signing_keys: Vec<KeyId>,
}

impl VerifiedRegistryIndex {
    /// The id of the trust root this registry index was verified against.
    #[must_use]
    pub fn root_id(&self) -> &TrustRootId {
        &self.root
    }

    /// The registry index version.
    #[must_use]
    pub fn version(&self) -> Version {
        self.version
    }

    /// When the registry index expires.
    #[must_use]
    pub fn expires_at(&self) -> Timestamp {
        self.expires_at
    }

    /// The pack listed as `id`, `None` when the index does not list it.
    #[must_use]
    pub fn pack(&self, id: &PackId) -> Option<&PackEntry> {
        self.packs.get(id)
    }

    /// The distinct `registry` keys that signed this registry index.
    pub(crate) fn signing_keys(&self) -> &[KeyId] {
        &self.signing_keys
    }

    /// The pin of the publishers list this index was verified against.
    pub(crate) fn pin(&self) -> &PublishersListPin {
        &self.pin
    }
}
