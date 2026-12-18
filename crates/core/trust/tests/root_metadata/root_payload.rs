// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Root metadata payloads (design.md "Root metadata") listing the five roles of a primary root,
//! each a set of seeded signing keys with a threshold; envelopes of them signed by a threshold of
//! the `root` keys; and their verification with both fake algorithms.

use std::num::NonZeroU32;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{Role, RoleKeys, SignatureAlgorithm, TrustError, VerifiedRoot, verify_root};
use serde_json::{Map, Value, json};

use crate::fake_signature_algorithm::FakeSignatureAlgorithm;
use crate::signing_key::SigningKey;

pub const ROOT_PAYLOAD_TYPE: &str = "application/vnd.nolishido.root+json";
pub const PUBLISHERS_LIST_PAYLOAD_TYPE: &str = "application/vnd.nolishido.publishers-list+json";

pub const THRESHOLD_ONE: NonZeroU32 = NonZeroU32::MIN;
pub const THRESHOLD_TWO: NonZeroU32 = NonZeroU32::MIN.saturating_add(1);

const VERSION: u64 = 1;
const EXPIRES_AT: u64 = 1_893_456_000;

/// One role of the root metadata: its signing keys and threshold.
pub struct RootRole {
    keys: Vec<SigningKey>,
    threshold: NonZeroU32,
}

impl RootRole {
    /// A role of one key per seed, in order, with `threshold`.
    pub fn new(seeds: &[u8], threshold: NonZeroU32) -> Self {
        Self {
            keys: seeds.iter().map(|seed| SigningKey::new(*seed)).collect(),
            threshold,
        }
    }

    /// The keys and threshold this role lists, as the verifier is expected to return them.
    pub fn role_keys(&self) -> RoleKeys {
        RoleKeys::new(
            self.keys.iter().map(SigningKey::role_key).collect(),
            self.threshold,
        )
    }

    /// The first `threshold` keys of this role.
    fn threshold_signers(&self) -> impl Iterator<Item = &SigningKey> {
        let threshold = usize::try_from(self.threshold.get()).unwrap_or(usize::MAX);
        self.keys.iter().take(threshold)
    }

    fn listed(&self) -> Value {
        let keys: Vec<Value> = self.keys.iter().map(SigningKey::listed).collect();
        json!({
            "keys": keys,
            "threshold": self.threshold.get(),
        })
    }
}

/// The five roles of a primary root, each of distinct keys.
pub struct PrimaryRoles {
    pub root: RootRole,
    pub publishers: RootRole,
    pub registry: RootRole,
    pub release: RootRole,
    pub licence: RootRole,
}

impl PrimaryRoles {
    /// `root`: three keys, threshold 2; `publishers`: two keys, threshold 2; `registry`,
    /// `release` and `licence`: one key, threshold 1.
    pub fn primary() -> Self {
        Self {
            root: RootRole::new(&[0x11, 0x12, 0x13], THRESHOLD_TWO),
            publishers: RootRole::new(&[0x21, 0x22], THRESHOLD_TWO),
            registry: RootRole::new(&[0x31], THRESHOLD_ONE),
            release: RootRole::new(&[0x41], THRESHOLD_ONE),
            licence: RootRole::new(&[0x51], THRESHOLD_ONE),
        }
    }

    /// Each role with its member name in `roles` and its `Role`.
    pub fn listed(&self) -> [(&'static str, Role, &RootRole); 5] {
        [
            ("root", Role::Root, &self.root),
            ("publishers", Role::Publishers, &self.publishers),
            ("registry", Role::Registry, &self.registry),
            ("release", Role::Release, &self.release),
            ("licence", Role::Licence, &self.licence),
        ]
    }

    /// The members of root metadata version 1 listing these roles.
    pub fn payload(&self) -> Map<String, Value> {
        let roles: Map<String, Value> = self
            .listed()
            .into_iter()
            .map(|(name, _, role)| (name.to_owned(), role.listed()))
            .collect();
        let mut members = Map::new();
        members.insert("version".to_owned(), json!(VERSION));
        members.insert("expires_at".to_owned(), json!(EXPIRES_AT));
        members.insert("roles".to_owned(), Value::Object(roles));
        members
    }

    /// An envelope of `payload_type` carrying the root metadata made of `payload`, signed with
    /// both algorithms by a threshold of these roles' `root` keys.
    pub fn signed_by_root(&self, payload_type: &str, payload: Map<String, Value>) -> String {
        let payload = Value::Object(payload).to_string();
        let signatures: Vec<Value> = self
            .root
            .threshold_signers()
            .flat_map(|key| key.hybrid_entries(payload_type, payload.as_bytes()))
            .collect();
        json!({
            "payloadType": payload_type,
            "payload": STANDARD.encode(payload.as_bytes()),
            "signatures": signatures,
        })
        .to_string()
    }
}

/// Verifies `envelope` as initial root metadata with both fake algorithms.
pub fn verify(envelope: &str) -> Result<VerifiedRoot, TrustError> {
    let ed25519 = FakeSignatureAlgorithm::ed25519();
    let ml_dsa_65 = FakeSignatureAlgorithm::ml_dsa_65();
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&ed25519, &ml_dsa_65];
    verify_root(envelope.as_bytes(), &algorithms)
}
