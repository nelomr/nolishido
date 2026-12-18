// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::HashMap;

use super::{
    AcquiredPublishersList, PackId, Role, SignedEnvelope, Timestamp, TrustError, TrustRootId,
    VerifiedRoot, Version, by_unique_id, reserved_payload_type, verify_signatures,
};
use crate::ports::{Digest, SignatureAlgorithm};

/// The payload of `envelope`, which must carry a registry index.
///
/// # Errors
///
/// [`TrustError::WrongPayloadType`] when the envelope carries another payload type.
pub(crate) fn registry_index_payload(envelope: &SignedEnvelope) -> Result<&[u8], TrustError> {
    envelope.payload_of_type(reserved_payload_type(Role::Registry))
}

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

/// A well-formed registry index, not yet checked against the `registry` keys of a trusted root nor
/// against the publishers list it pins.
#[derive(Debug)]
pub(crate) struct UnverifiedRegistryIndex {
    version: Version,
    expires_at: Timestamp,
    pin: PublishersListPin,
    packs: HashMap<PackId, PackEntry>,
}

impl UnverifiedRegistryIndex {
    /// A registry index pinning `pin` and listing `packs`.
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

    /// Authenticates this registry index when `envelope`, which carries it, is signed by a
    /// threshold of the `registry` keys of `root`; its pin is checked next.
    ///
    /// # Errors
    ///
    /// [`TrustError::RoleNotListed`] when `root` delegates no `registry` role, and
    /// [`TrustError::ThresholdNotMet`] when fewer distinct `registry` keys signed than its
    /// threshold.
    pub(crate) fn authenticate(
        self,
        envelope: SignedEnvelope,
        root: &VerifiedRoot,
        algorithms: &[&dyn SignatureAlgorithm],
    ) -> Result<UnpinnedRegistryIndex, TrustError> {
        verify_signatures(envelope, root.require_role(Role::Registry)?, algorithms)?;
        Ok(UnpinnedRegistryIndex {
            root: root.id().clone(),
            index: self,
        })
    }
}

/// A registry index signed by a threshold of the `registry` keys of the trust root `root`, its pin
/// not checked yet.
#[derive(Debug)]
pub(crate) struct UnpinnedRegistryIndex {
    root: TrustRootId,
    index: UnverifiedRegistryIndex,
}

impl UnpinnedRegistryIndex {
    /// Trusts this registry index when the acquired `publishers_list` is bound to the same trust
    /// root and the index pins it, whose SHA-256 `digest` computes.
    ///
    /// # Errors
    ///
    /// [`TrustError::RootMismatch`] when `publishers_list` is bound to another trust root,
    /// [`TrustError::PinMismatch`] when the index pins another publishers list version or hash,
    /// and [`TrustError::DigestUnavailable`] when the digest cannot be computed.
    pub(crate) fn pinning(
        self,
        publishers_list: &AcquiredPublishersList,
        digest: &dyn Digest,
    ) -> Result<VerifiedRegistryIndex, TrustError> {
        let Self { root, index } = self;
        root.require_same(publishers_list.root_id())?;
        let verified = VerifiedRegistryIndex {
            root,
            version: index.version,
            expires_at: index.expires_at,
            pin: index.pin,
            packs: index.packs,
        };
        verified.pin.check(publishers_list, digest)?;
        Ok(verified)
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

    /// The pin of the publishers list this index was verified against.
    pub(crate) fn pin(&self) -> &PublishersListPin {
        &self.pin
    }
}
