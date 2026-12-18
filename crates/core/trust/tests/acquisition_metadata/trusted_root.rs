// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The trusted root of the scenarios: root metadata version 1 delegating the `root`,
//! `publishers` and `registry` roles (or all but one of the last two), verified through
//! `verify_root` against its own `root` keys.

use nolishido_trust::{Role, TrustError, VerifiedRoot, verify_root};
use serde_json::{Map, Value, json};

use crate::signed_envelope::{ROOT_PAYLOAD_TYPE, signed_by, with_fake_algorithms};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_ONE, THRESHOLD_TWO};

const ROOT_VERSION: u64 = 1;
/// The `expires_at` of the trusted root unless a scenario chooses another.
pub const ROOT_EXPIRES_AT: u64 = 1_893_456_000;

/// The keys of the roles the trusted root delegates, each of distinct seeds.
pub struct RootRoles {
    pub root: SigningKeySet,
    pub publishers: SigningKeySet,
    pub registry: SigningKeySet,
}

impl RootRoles {
    /// `root`: one key, threshold 1; `publishers`: two keys, threshold 2; `registry`: one key,
    /// threshold 1.
    pub fn seeded() -> Self {
        Self {
            root: SigningKeySet::new(&[0x11], THRESHOLD_ONE),
            publishers: SigningKeySet::new(&[0x21, 0x22], THRESHOLD_TWO),
            registry: SigningKeySet::new(&[0x31], THRESHOLD_ONE),
        }
    }

    /// Root metadata delegating the `root`, `publishers` and `registry` roles, signed by its
    /// `root` keys and verified.
    pub fn trusted_root(&self) -> Result<VerifiedRoot, TrustError> {
        self.root_delegating(ROOT_EXPIRES_AT, |_| true)
    }

    /// Root metadata delegating the `root`, `publishers` and `registry` roles and expiring at
    /// `expires_at`, signed by its `root` keys and verified.
    pub fn trusted_root_expiring_at(&self, expires_at: u64) -> Result<VerifiedRoot, TrustError> {
        self.root_delegating(expires_at, |_| true)
    }

    /// Root metadata delegating the `root`, `publishers` and `registry` roles except `missing`,
    /// signed by its `root` keys and verified.
    pub fn trusted_root_without(&self, missing: Role) -> Result<VerifiedRoot, TrustError> {
        self.root_delegating(ROOT_EXPIRES_AT, |role| role != missing)
    }

    fn root_delegating(
        &self,
        expires_at: u64,
        delegates: impl Fn(Role) -> bool,
    ) -> Result<VerifiedRoot, TrustError> {
        let roles: Map<String, Value> = [
            ("root", Role::Root, &self.root),
            ("publishers", Role::Publishers, &self.publishers),
            ("registry", Role::Registry, &self.registry),
        ]
        .into_iter()
        .filter(|(_, role, _)| *role == Role::Root || delegates(*role))
        .map(|(name, _, set)| {
            let (keys, threshold) = set.listed();
            (
                name.to_owned(),
                json!({ "keys": keys, "threshold": threshold }),
            )
        })
        .collect();
        let mut payload = Map::new();
        payload.insert("version".to_owned(), json!(ROOT_VERSION));
        payload.insert("expires_at".to_owned(), json!(expires_at));
        payload.insert("roles".to_owned(), Value::Object(roles));
        let envelope = signed_by(&[&self.root], ROOT_PAYLOAD_TYPE, payload);
        with_fake_algorithms(|algorithms| verify_root(envelope.as_bytes(), algorithms))
    }
}
