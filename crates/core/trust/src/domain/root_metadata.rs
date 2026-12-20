// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::{HashMap, HashSet};

use super::{
    HttpsUrl, KeyId, RoleKey, RoleKeys, SignedEnvelope, Timestamp, TrustError, TrustRootId,
    Version, reserved_payload_type, verify_signatures,
};
use crate::ports::{Digest, SignatureAlgorithm};

/// A role that root metadata delegates keys and a threshold to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Role {
    Root,
    Publishers,
    Registry,
    Release,
    Licence,
    Timestamp,
}

/// The payload of `envelope`, which must carry root metadata.
///
/// # Errors
///
/// [`TrustError::WrongPayloadType`] when the envelope carries another payload type.
pub(crate) fn root_payload(envelope: &SignedEnvelope) -> Result<&[u8], TrustError> {
    envelope.payload_of_type(reserved_payload_type(Role::Root))
}

/// Well-formed root metadata whose every role can reach its threshold, not yet checked against
/// its own `root` keys.
#[derive(Debug)]
pub(crate) struct UnverifiedRoot {
    version: Version,
    expires_at: Timestamp,
    root: RoleKeys,
    delegated: HashMap<Role, RoleKeys>,
    registry_url: Option<String>,
}

impl UnverifiedRoot {
    /// Root metadata listing `root` and the `delegated` roles, whose declared key ids are checked
    /// against the key ids computed through `digest` before the thresholds are counted.
    ///
    /// # Errors
    ///
    /// [`TrustError::KeyIdMismatch`] when a key declares another key id than the one computed from
    /// its public keys, [`TrustError::DigestUnavailable`] when `digest` cannot compute a key id, and
    /// [`TrustError::RoleThresholdUnreachable`] when a role lists fewer distinct key ids than its
    /// threshold.
    pub(crate) fn new(
        version: Version,
        expires_at: Timestamp,
        root: RoleKeys,
        delegated: HashMap<Role, RoleKeys>,
        digest: &dyn Digest,
    ) -> Result<Self, TrustError> {
        root.check_key_ids(digest)?;
        delegated
            .values()
            .try_for_each(|role| role.check_key_ids(digest))?;
        if threshold_reachable(&root) && delegated.values().all(threshold_reachable) {
            Ok(Self {
                version,
                expires_at,
                root,
                delegated,
                registry_url: None,
            })
        } else {
            Err(TrustError::RoleThresholdUnreachable)
        }
    }

    /// This root metadata carrying `registry_url`, its registry location, not parsed until the
    /// signatures are verified.
    pub(crate) fn with_registry_url(self, registry_url: Option<String>) -> Self {
        Self {
            registry_url,
            ..self
        }
    }

    /// Trusts this root metadata when `envelope`, which carries it, is signed by a threshold of
    /// its own `root` keys, then parses its registry location, then computes its trust root id
    /// from its `root` key ids and threshold through `digest`.
    ///
    /// # Errors
    ///
    /// [`TrustError::ThresholdNotMet`] when fewer distinct `root` keys signed than its threshold,
    /// [`TrustError::RegistryUrlNotHttps`] when its registry location is not an HTTPS URL with a
    /// host and no user information, and [`TrustError::DigestUnavailable`] when `digest` cannot
    /// compute the trust root id.
    pub(crate) fn verify(
        self,
        envelope: SignedEnvelope,
        algorithms: &[&dyn SignatureAlgorithm],
        digest: &dyn Digest,
    ) -> Result<VerifiedRoot, TrustError> {
        verify_signatures(envelope, &self.root, algorithms)?;
        let registry_url = self.registry_location()?;
        let root_key_ids: Vec<KeyId> = self
            .root
            .keys()
            .iter()
            .map(|key| key.id().clone())
            .collect();
        let id = TrustRootId::compute(&root_key_ids, self.root.threshold(), digest)?;
        Ok(self.trusted_as(id, registry_url))
    }

    /// Trusts this root metadata as the rotation of `trusted` when `envelope`, which carries it,
    /// is signed by a threshold of the `trusted` `root` keys, then by a threshold of its own
    /// `root` keys, and its version is exactly the `trusted` version plus one; a key listed in
    /// both sets counts in both. The rotated root keeps the trust root id of `trusted` and carries
    /// its own registry location.
    ///
    /// # Errors
    ///
    /// [`TrustError::ThresholdNotMet`] when fewer distinct `trusted` or own `root` keys signed than
    /// their thresholds, [`TrustError::RootVersionNotNext`] when the version is not the next, and
    /// [`TrustError::RegistryUrlNotHttps`] when its registry location is not an HTTPS URL with a
    /// host and no user information.
    pub(crate) fn rotate_from(
        self,
        trusted: &VerifiedRoot,
        envelope: SignedEnvelope,
        algorithms: &[&dyn SignatureAlgorithm],
    ) -> Result<VerifiedRoot, TrustError> {
        verify_signatures(envelope.clone(), &trusted.root, algorithms)?;
        verify_signatures(envelope, &self.root, algorithms)?;
        if !self.version.follows(trusted.version) {
            return Err(TrustError::RootVersionNotNext);
        }
        let registry_url = self.registry_location()?;
        Ok(self.trusted_as(trusted.id.clone(), registry_url))
    }

    /// The registry location of this root metadata, `None` when it carries none.
    ///
    /// # Errors
    ///
    /// [`TrustError::RegistryUrlNotHttps`] when it is not an HTTPS URL with a host and no user
    /// information.
    fn registry_location(&self) -> Result<Option<HttpsUrl>, TrustError> {
        self.registry_url
            .as_deref()
            .map(HttpsUrl::parse)
            .transpose()
    }

    /// This root metadata, trusted as the trust root `id` with the parsed `registry_url`.
    fn trusted_as(self, id: TrustRootId, registry_url: Option<HttpsUrl>) -> VerifiedRoot {
        VerifiedRoot {
            id,
            version: self.version,
            expires_at: self.expires_at,
            root: self.root,
            delegated: self.delegated,
            registry_url,
        }
    }
}

/// Whether `role` (a role of root metadata or a publisher) lists at least its threshold of
/// distinct key ids.
pub(crate) fn threshold_reachable(role: &RoleKeys) -> bool {
    let distinct_key_ids: HashSet<_> = role.keys().iter().map(RoleKey::id).collect();
    role.threshold_met(distinct_key_ids.len())
}

/// Root metadata signed by a threshold of its own `root` keys; built only by the verifier.
#[derive(Debug)]
pub struct VerifiedRoot {
    id: TrustRootId,
    version: Version,
    expires_at: Timestamp,
    root: RoleKeys,
    delegated: HashMap<Role, RoleKeys>,
    registry_url: Option<HttpsUrl>,
}

impl VerifiedRoot {
    /// The id of the trust root this root metadata belongs to.
    #[must_use]
    pub fn id(&self) -> &TrustRootId {
        &self.id
    }

    /// The root metadata version.
    #[must_use]
    pub fn version(&self) -> Version {
        self.version
    }

    /// When the root metadata expires.
    #[must_use]
    pub fn expires_at(&self) -> Timestamp {
        self.expires_at
    }

    /// The registry location of this trust root, `None` when the root metadata carries no
    /// `registry_url`.
    #[must_use]
    pub fn registry_url(&self) -> Option<&HttpsUrl> {
        self.registry_url.as_ref()
    }

    /// The keys and threshold of `role`, `None` when the root metadata does not list it.
    #[must_use]
    pub fn role_keys(&self, role: Role) -> Option<&RoleKeys> {
        match role {
            Role::Root => Some(&self.root),
            _ => self.delegated.get(&role),
        }
    }

    /// The keys and threshold of `role`, which the artefact being verified needs.
    ///
    /// # Errors
    ///
    /// [`TrustError::RoleNotListed`] when the root metadata does not list `role`.
    pub(crate) fn require_role(&self, role: Role) -> Result<&RoleKeys, TrustError> {
        self.role_keys(role).ok_or(TrustError::RoleNotListed(role))
    }
}
