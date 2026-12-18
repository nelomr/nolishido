// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::{HashMap, HashSet};

use super::{RoleKey, RoleKeys, SignedEnvelope, Timestamp, TrustError, Version, verify_signatures};
use crate::ports::SignatureAlgorithm;

/// The payload type of an envelope carrying root metadata.
const ROOT_PAYLOAD_TYPE: &str = "application/vnd.nolishido.root+json";

/// A role that root metadata delegates keys and a threshold to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    Root,
    Publishers,
    Registry,
    Release,
    Licence,
}

/// The payload of `envelope`, which must carry root metadata.
///
/// # Errors
///
/// [`TrustError::WrongPayloadType`] when the envelope carries another payload type.
pub(crate) fn root_payload(envelope: &SignedEnvelope) -> Result<&[u8], TrustError> {
    if envelope.payload_type() == ROOT_PAYLOAD_TYPE {
        Ok(envelope.payload())
    } else {
        Err(TrustError::WrongPayloadType)
    }
}

/// Well-formed root metadata whose every role can reach its threshold, not yet checked against
/// its own `root` keys.
#[derive(Debug)]
pub(crate) struct UnverifiedRoot {
    version: Version,
    expires_at: Timestamp,
    root: RoleKeys,
    delegated: HashMap<Role, RoleKeys>,
}

impl UnverifiedRoot {
    /// Root metadata listing `root` and the `delegated` roles.
    ///
    /// # Errors
    ///
    /// [`TrustError::RoleThresholdUnreachable`] when a role lists fewer distinct key ids than its
    /// threshold.
    pub(crate) fn new(
        version: Version,
        expires_at: Timestamp,
        root: RoleKeys,
        delegated: HashMap<Role, RoleKeys>,
    ) -> Result<Self, TrustError> {
        if threshold_reachable(&root) && delegated.values().all(threshold_reachable) {
            Ok(Self {
                version,
                expires_at,
                root,
                delegated,
            })
        } else {
            Err(TrustError::RoleThresholdUnreachable)
        }
    }

    /// Trusts this root metadata when `envelope`, which carries it, is signed by a threshold of
    /// its own `root` keys.
    ///
    /// # Errors
    ///
    /// [`TrustError::ThresholdNotMet`] when fewer distinct `root` keys signed than its threshold.
    pub(crate) fn verify(
        self,
        envelope: SignedEnvelope,
        algorithms: &[&dyn SignatureAlgorithm],
    ) -> Result<VerifiedRoot, TrustError> {
        verify_signatures(envelope, &self.root, algorithms)?;
        let mut roles = self.delegated;
        roles.insert(Role::Root, self.root);
        Ok(VerifiedRoot::new(self.version, self.expires_at, roles))
    }
}

/// Whether `role` lists at least its threshold of distinct key ids.
fn threshold_reachable(role: &RoleKeys) -> bool {
    let distinct_key_ids: HashSet<_> = role.keys().iter().map(RoleKey::id).collect();
    role.threshold_met(distinct_key_ids.len())
}

/// Root metadata signed by a threshold of its own `root` keys; built only by the verifier.
#[derive(Debug)]
pub struct VerifiedRoot {
    version: Version,
    expires_at: Timestamp,
    roles: HashMap<Role, RoleKeys>,
}

impl VerifiedRoot {
    pub(crate) fn new(
        version: Version,
        expires_at: Timestamp,
        roles: HashMap<Role, RoleKeys>,
    ) -> Self {
        Self {
            version,
            expires_at,
            roles,
        }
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

    /// The keys and threshold of `role`, `None` when the root metadata does not list it.
    #[must_use]
    pub fn role_keys(&self, role: Role) -> Option<&RoleKeys> {
        self.roles.get(&role)
    }
}
