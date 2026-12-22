// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::HashMap;

use super::{
    ApiHost, KeyId, PublisherId, RoleKeys, Timestamp, TrustError, TrustRootId, VerifiedEnvelope,
    VerifiedRoot, Version, by_unique_id, threshold_reachable,
};
use crate::ports::Digest;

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

/// The well-formed content of a verified envelope that carries a publishers list, whose every
/// publisher can reach its threshold.
#[derive(Debug)]
pub(crate) struct PublishersListContent {
    version: Version,
    expires_at: Timestamp,
    publishers: HashMap<PublisherId, Publisher>,
}

impl PublishersListContent {
    /// The content listing `publishers`, whose declared key ids are checked against the key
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

    /// The verified list with this content, read from `signed`, which `root` accepted.
    pub(crate) fn verified(
        self,
        signed: VerifiedEnvelope,
        root: &VerifiedRoot,
    ) -> VerifiedPublishersList {
        let (signed_payload, signing_keys) = signed.into_parts();
        VerifiedPublishersList {
            root: root.id().clone(),
            version: self.version,
            expires_at: self.expires_at,
            publishers: self.publishers,
            signed_payload,
            signing_keys,
        }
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
    /// The distinct `publishers` keys that signed this list.
    signing_keys: Vec<KeyId>,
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

    /// The distinct `publishers` keys that signed this publishers list.
    pub(crate) fn signing_keys(&self) -> &[KeyId] {
        &self.signing_keys
    }

    /// The exact signed payload bytes of this publishers list.
    pub(crate) fn signed_payload(&self) -> &[u8] {
        &self.signed_payload
    }
}
