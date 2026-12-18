// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::num::NonZeroU32;

use super::{AlgorithmId, KeyId};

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

    /// Whether `distinct_signing_keys` reaches the role's threshold; a threshold this platform
    /// cannot represent is never met (fail closed).
    pub(crate) fn threshold_met(&self, distinct_signing_keys: usize) -> bool {
        usize::try_from(self.threshold.get())
            .is_ok_and(|threshold| distinct_signing_keys >= threshold)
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

    /// The raw public key this key pair holds for `algorithm`.
    pub(crate) fn public_key(&self, algorithm: AlgorithmId) -> &[u8] {
        match algorithm {
            AlgorithmId::Ed25519 => &self.ed25519,
            AlgorithmId::MlDsa65 => &self.ml_dsa_65,
        }
    }
}
