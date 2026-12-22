// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Sets of seeded signing keys with a threshold: the shape shared by a role of the root metadata
//! and a publisher of the publishers list.

use std::num::NonZeroU32;

use nolishido_trust::{KeyId, RoleKeys};
use serde_json::{Value, json};

use crate::signing_key::SigningKey;

pub const THRESHOLD_ONE: NonZeroU32 = NonZeroU32::MIN;
pub const THRESHOLD_TWO: NonZeroU32 = NonZeroU32::MIN.saturating_add(1);

/// Signing keys and a threshold.
pub struct SigningKeySet {
    keys: Vec<SigningKey>,
    threshold: NonZeroU32,
}

impl SigningKeySet {
    /// One key per seed, in order, with `threshold`.
    pub fn new(seeds: &[u8], threshold: NonZeroU32) -> Self {
        Self::of_keys(
            seeds.iter().map(|seed| SigningKey::new(*seed)).collect(),
            threshold,
        )
    }

    /// `keys`, in order, with `threshold`.
    pub fn of_keys(keys: Vec<SigningKey>, threshold: NonZeroU32) -> Self {
        Self { keys, threshold }
    }

    /// The keys and threshold this set lists, as the verifier is expected to return them.
    pub fn role_keys(&self) -> RoleKeys {
        RoleKeys::new(
            self.keys.iter().map(SigningKey::role_key).collect(),
            self.threshold,
        )
    }

    /// The key id of each key of this set, in order.
    pub fn key_ids(&self) -> impl Iterator<Item = KeyId> {
        self.keys
            .iter()
            .map(|key| KeyId::new(key.declared_id().to_owned()))
    }

    /// The first `threshold` keys of this set.
    pub fn threshold_signers(&self) -> impl Iterator<Item = &SigningKey> {
        let threshold = usize::try_from(self.threshold.get()).unwrap_or(usize::MAX);
        self.keys.iter().take(threshold)
    }

    /// The `keys` and `threshold` members listing this set.
    pub fn listed(&self) -> (Value, Value) {
        let keys: Vec<Value> = self.keys.iter().map(SigningKey::listed).collect();
        (json!(keys), json!(self.threshold.get()))
    }
}
