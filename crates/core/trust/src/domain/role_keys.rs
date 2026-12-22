// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::HashSet;
use std::num::NonZeroU32;

use super::{AlgorithmId, KeyId, TrustError, Version};
use crate::ports::Digest;

/// The keys of one role and how many distinct keys must sign.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RoleKeys {
    keys: Vec<RoleKey>,
    threshold: NonZeroU32,
}

impl RoleKeys {
    /// The role's keys and its threshold of distinct keys; a zero threshold cannot be built.
    #[must_use]
    pub fn new(keys: Vec<RoleKey>, threshold: NonZeroU32) -> Self {
        Self { keys, threshold }
    }

    pub(crate) fn keys(&self) -> &[RoleKey] {
        &self.keys
    }

    /// How many distinct keys of the role must sign.
    pub(crate) fn threshold(&self) -> NonZeroU32 {
        self.threshold
    }

    /// Checks that every key declares the key id computed from its public keys through `digest`.
    ///
    /// # Errors
    ///
    /// [`TrustError::KeyIdMismatch`] when a key declares another key id, and
    /// [`TrustError::DigestUnavailable`] when `digest` cannot compute a key id.
    pub(crate) fn check_key_ids(&self, digest: &dyn Digest) -> Result<(), TrustError> {
        self.keys.iter().try_for_each(|key| key.check_id(digest))
    }

    /// Whether `distinct_signing_keys` reaches the role's threshold; a threshold this platform
    /// cannot represent is never met (fail closed).
    pub(crate) fn threshold_met(&self, distinct_signing_keys: usize) -> bool {
        usize::try_from(self.threshold.get())
            .is_ok_and(|threshold| distinct_signing_keys >= threshold)
    }

    /// Whether the distinct keys of the role that are in `signing_keys` reach its threshold.
    pub(crate) fn threshold_met_by(&self, signing_keys: &[KeyId]) -> bool {
        let signed = self
            .distinct_key_ids()
            .into_iter()
            .filter(|id| signing_keys.contains(id))
            .count();
        self.threshold_met(signed)
    }

    /// The highest version that at least the threshold of these keys have reached, `highest` giving
    /// the one of each key; `None` when fewer keys have one. A key listed twice counts once.
    ///
    /// # Errors
    ///
    /// The error of `highest`, as it is.
    pub fn version_floor<E>(
        &self,
        highest: impl Fn(&KeyId) -> Result<Option<Version>, E>,
    ) -> Result<Option<Version>, E> {
        let mut versions = self
            .distinct_key_ids()
            .into_iter()
            .filter_map(|id| highest(id).transpose())
            .collect::<Result<Vec<_>, _>>()?;
        versions.sort_unstable_by(|one, other| other.cmp(one));
        let floor = usize::try_from(self.threshold.get() - 1)
            .ok()
            .and_then(|above| versions.get(above).copied());
        Ok(floor)
    }

    /// The key ids of the role, each once.
    pub(crate) fn distinct_key_ids(&self) -> HashSet<&KeyId> {
        self.keys.iter().map(RoleKey::id).collect()
    }
}

/// One key of a role: its key id and its raw Ed25519 and ML-DSA-65 public keys.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RoleKey {
    id: KeyId,
    ed25519: Vec<u8>,
    ml_dsa_65: Vec<u8>,
}

impl RoleKey {
    /// A key pair named by `id`, with raw public keys.
    #[must_use]
    pub fn new(id: KeyId, ed25519: Vec<u8>, ml_dsa_65: Vec<u8>) -> Self {
        Self {
            id,
            ed25519,
            ml_dsa_65,
        }
    }

    /// The key id that names this key pair.
    pub(crate) fn id(&self) -> &KeyId {
        &self.id
    }

    /// Checks that `id` is the key id computed from the public keys through `digest`.
    fn check_id(&self, digest: &dyn Digest) -> Result<(), TrustError> {
        let computed = KeyId::compute(&self.ed25519, &self.ml_dsa_65, digest)
            .map_err(|_| TrustError::DigestUnavailable)?;
        if computed == self.id {
            Ok(())
        } else {
            Err(TrustError::KeyIdMismatch)
        }
    }

    /// The raw public key this key pair holds for `algorithm`.
    pub(crate) fn public_key(&self, algorithm: AlgorithmId) -> &[u8] {
        match algorithm {
            AlgorithmId::Ed25519 => &self.ed25519,
            AlgorithmId::MlDsa65 => &self.ml_dsa_65,
        }
    }
}
