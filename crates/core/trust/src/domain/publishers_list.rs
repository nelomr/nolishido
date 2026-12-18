// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::HashMap;

use super::{
    ApiHost, PublisherId, Role, RoleKeys, SignedEnvelope, Timestamp, TrustError, TrustRootId,
    VerifiedRoot, Version, by_unique_id, reserved_payload_type, threshold_reachable,
    verify_signatures,
};
use crate::ports::{Digest, SignatureAlgorithm};

/// The payload of `envelope`, which must carry a publishers list.
///
/// # Errors
///
/// [`TrustError::WrongPayloadType`] when the envelope carries another payload type.
pub(crate) fn publishers_list_payload(envelope: &SignedEnvelope) -> Result<&[u8], TrustError> {
    envelope.payload_of_type(reserved_payload_type(Role::Publishers))
}

/// One publisher of the publishers list: its id, keys and threshold, and allowed API hosts.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Publisher {
    id: PublisherId,
    keys: RoleKeys,
    api_hosts: Vec<ApiHost>,
}

impl Publisher {
    pub(crate) fn new(id: PublisherId, keys: RoleKeys, api_hosts: Vec<ApiHost>) -> Self {
        Self {
            id,
            keys,
            api_hosts,
        }
    }

    /// The publisher id.
    #[must_use]
    pub fn id(&self) -> &PublisherId {
        &self.id
    }

    /// The publisher's keys and threshold.
    #[must_use]
    pub fn keys(&self) -> &RoleKeys {
        &self.keys
    }

    /// The API hosts the publisher's packs may call.
    #[must_use]
    pub fn api_hosts(&self) -> &[ApiHost] {
        &self.api_hosts
    }
}

/// A well-formed publishers list whose every publisher can reach its threshold, not yet checked
/// against the `publishers` keys of a trusted root.
#[derive(Debug)]
pub(crate) struct UnverifiedPublishersList {
    version: Version,
    expires_at: Timestamp,
    publishers: HashMap<PublisherId, Publisher>,
}

impl UnverifiedPublishersList {
    /// A publishers list listing `publishers`, whose declared key ids are checked against the key
    /// ids computed through `digest` before the thresholds are counted.
    ///
    /// # Errors
    ///
    /// [`TrustError::Malformed`] with [`MalformedReason::Shape`](super::MalformedReason::Shape) when
    /// a publisher id is listed more than once, [`TrustError::KeyIdMismatch`] when a publisher key
    /// declares another key id than the one computed from its public keys,
    /// [`TrustError::DigestUnavailable`] when `digest` cannot compute a key id, and
    /// [`TrustError::RoleThresholdUnreachable`] when a publisher lists fewer distinct key ids than
    /// its threshold.
    pub(crate) fn new(
        version: Version,
        expires_at: Timestamp,
        publishers: Vec<Publisher>,
        digest: &dyn Digest,
    ) -> Result<Self, TrustError> {
        let publishers = by_unique_id(publishers, Publisher::id)?;
        publishers
            .values()
            .try_for_each(|publisher| publisher.keys.check_key_ids(digest))?;
        if publishers
            .values()
            .all(|publisher| threshold_reachable(&publisher.keys))
        {
            Ok(Self {
                version,
                expires_at,
                publishers,
            })
        } else {
            Err(TrustError::RoleThresholdUnreachable)
        }
    }

    /// Trusts this publishers list when `envelope`, which carries it, is signed by a threshold of
    /// the `publishers` keys of `root`.
    ///
    /// # Errors
    ///
    /// [`TrustError::RoleNotListed`] when `root` delegates no `publishers` role, and
    /// [`TrustError::ThresholdNotMet`] when fewer distinct `publishers` keys signed than its
    /// threshold.
    pub(crate) fn verify(
        self,
        envelope: SignedEnvelope,
        root: &VerifiedRoot,
        algorithms: &[&dyn SignatureAlgorithm],
    ) -> Result<VerifiedPublishersList, TrustError> {
        let role = root.require_role(Role::Publishers)?;
        let signed_payload = verify_signatures(envelope, role, algorithms)?.into_payload();
        Ok(VerifiedPublishersList {
            root: root.id().clone(),
            version: self.version,
            expires_at: self.expires_at,
            publishers: self.publishers,
            signed_payload,
        })
    }
}

/// A publishers list signed by a threshold of the `publishers` keys, bound to the id of the trust
/// root it was verified against; built only by the verifier.
#[derive(Debug)]
pub struct VerifiedPublishersList {
    /// The id of the trust root this list was verified against.
    root: TrustRootId,
    version: Version,
    expires_at: Timestamp,
    publishers: HashMap<PublisherId, Publisher>,
    /// The exact signed payload bytes, which a registry index pins by their SHA-256.
    signed_payload: Vec<u8>,
}

impl VerifiedPublishersList {
    /// The id of the trust root this publishers list was verified against.
    #[must_use]
    pub fn root_id(&self) -> &TrustRootId {
        &self.root
    }

    /// The publishers list version.
    #[must_use]
    pub fn version(&self) -> Version {
        self.version
    }

    /// When the publishers list expires.
    #[must_use]
    pub fn expires_at(&self) -> Timestamp {
        self.expires_at
    }

    /// The publisher listed as `id`.
    ///
    /// # Errors
    ///
    /// [`TrustError::PublisherNotListed`] when the list does not hold `id`.
    pub fn require_publisher(&self, id: &PublisherId) -> Result<&Publisher, TrustError> {
        self.publishers
            .get(id)
            .ok_or(TrustError::PublisherNotListed)
    }

    /// The exact signed payload bytes of this publishers list.
    pub(crate) fn signed_payload(&self) -> &[u8] {
        &self.signed_payload
    }
}
