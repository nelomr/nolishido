// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Root metadata payloads listing the six roles of a primary root,
//! each a set of seeded signing keys with a threshold, at a chosen version; envelopes of them
//! signed by a threshold of the `root` keys of one or more roots; and their verification, as
//! initial root metadata or as a rotation of a trusted root, with both fake algorithms.

use std::num::NonZeroU32;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{
    AwsLcSha256, Role, RoleKeys, SignatureAlgorithm, TrustError, VerifiedRoot, verify_root,
};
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
        Self::of_keys(
            seeds.iter().map(|seed| SigningKey::new(*seed)).collect(),
            threshold,
        )
    }

    /// A role of `keys`, in order, with `threshold`.
    pub fn of_keys(keys: Vec<SigningKey>, threshold: NonZeroU32) -> Self {
        Self { keys, threshold }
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

    /// The keys and threshold of this role as a signed listing names them.
    pub fn listed(&self) -> Value {
        let keys: Vec<Value> = self.keys.iter().map(SigningKey::listed).collect();
        json!({
            "keys": keys,
            "threshold": self.threshold.get(),
        })
    }
}

/// The six roles of a primary root, each of distinct keys.
pub struct PrimaryRoles {
    pub root: RootRole,
    pub publishers: RootRole,
    pub registry: RootRole,
    pub release: RootRole,
    pub licence: RootRole,
    pub timestamp: RootRole,
}

impl PrimaryRoles {
    /// `root`: three keys, threshold 2; `publishers`: two keys, threshold 2; `registry`,
    /// `release`, `licence` and `timestamp`: one key, threshold 1.
    pub fn primary() -> Self {
        Self {
            root: RootRole::new(&[0x11, 0x12, 0x13], THRESHOLD_TWO),
            publishers: RootRole::new(&[0x21, 0x22], THRESHOLD_TWO),
            registry: RootRole::new(&[0x31], THRESHOLD_ONE),
            release: RootRole::new(&[0x41], THRESHOLD_ONE),
            licence: RootRole::new(&[0x51], THRESHOLD_ONE),
            timestamp: RootRole::new(&[0x56], THRESHOLD_ONE),
        }
    }

    /// Each role with its member name in `roles` and its `Role`.
    pub fn listed(&self) -> [(&'static str, Role, &RootRole); 6] {
        [
            ("root", Role::Root, &self.root),
            ("publishers", Role::Publishers, &self.publishers),
            ("registry", Role::Registry, &self.registry),
            ("release", Role::Release, &self.release),
            ("licence", Role::Licence, &self.licence),
            ("timestamp", Role::Timestamp, &self.timestamp),
        ]
    }

    /// Six roles of distinct keys, none shared with `primary`, with the same key counts and
    /// thresholds: the roles of the root metadata that rotates from it.
    pub fn successor() -> Self {
        Self {
            root: RootRole::new(&[0x61, 0x62, 0x63], THRESHOLD_TWO),
            publishers: RootRole::new(&[0x71, 0x72], THRESHOLD_TWO),
            registry: RootRole::new(&[0x81], THRESHOLD_ONE),
            release: RootRole::new(&[0x91], THRESHOLD_ONE),
            licence: RootRole::new(&[0xa1], THRESHOLD_ONE),
            timestamp: RootRole::new(&[0x96], THRESHOLD_ONE),
        }
    }

    /// The members of root metadata version 1 listing these roles.
    pub fn payload(&self) -> Map<String, Value> {
        self.payload_at(VERSION)
    }

    /// The members of root metadata `version` listing these roles.
    pub fn payload_at(&self, version: u64) -> Map<String, Value> {
        self.payload_listing(version, |_| true)
    }

    /// The members of root metadata version 1 listing these roles except `missing`.
    pub fn payload_without(&self, missing: Role) -> Map<String, Value> {
        self.payload_without_at(VERSION, missing)
    }

    /// The members of root metadata `version` listing these roles except `missing`.
    pub fn payload_without_at(&self, version: u64, missing: Role) -> Map<String, Value> {
        self.payload_listing(version, |role| role != missing)
    }

    /// The members of root metadata `version` listing those of these roles that `keeps` keeps.
    fn payload_listing(&self, version: u64, keeps: impl Fn(Role) -> bool) -> Map<String, Value> {
        let roles: Map<String, Value> = self
            .listed()
            .into_iter()
            .filter(|(_, role, _)| keeps(*role))
            .map(|(name, _, role)| (name.to_owned(), role.listed()))
            .collect();
        let mut members = Map::new();
        members.insert("version".to_owned(), json!(version));
        members.insert("expires_at".to_owned(), json!(EXPIRES_AT));
        members.insert("roles".to_owned(), Value::Object(roles));
        members
    }

    /// An envelope of `payload_type` carrying the root metadata made of `payload`, signed with
    /// both algorithms by a threshold of these roles' `root` keys.
    pub fn signed_by_root(&self, payload_type: &str, payload: Map<String, Value>) -> String {
        signed_by(&[&self.root], payload_type, payload)
    }

    /// An envelope of `payload_type` carrying the root metadata text `payload` as is, whatever
    /// its form, signed with both algorithms by a threshold of these roles' `root` keys.
    pub fn signed_text_by_root(&self, payload_type: &str, payload: &str) -> String {
        signed_text_by(&[&self.root], payload_type, payload)
    }
}

/// An envelope of `payload_type` carrying the root metadata made of `payload`, signed with both
/// algorithms by a threshold of the keys of each of `signers`.
pub fn signed_by(signers: &[&RootRole], payload_type: &str, payload: Map<String, Value>) -> String {
    signed_text_by(signers, payload_type, &Value::Object(payload).to_string())
}

/// An envelope of `payload_type` carrying the root metadata text `payload` as is, signed with
/// both algorithms by a threshold of the keys of each of `signers`.
pub fn signed_text_by(signers: &[&RootRole], payload_type: &str, payload: &str) -> String {
    let signatures: Vec<Value> = signers
        .iter()
        .flat_map(|role| role.threshold_signers())
        .flat_map(|key| key.hybrid_entries(payload_type, payload.as_bytes()))
        .collect();
    json!({
        "payloadType": payload_type,
        "payload": STANDARD.encode(payload.as_bytes()),
        "signatures": signatures,
    })
    .to_string()
}

/// `envelope` followed by the spaces that bring it to `length` bytes.
pub fn with_spaces_to(length: usize, envelope: String) -> String {
    let spaces = " ".repeat(length - envelope.len());
    envelope + &spaces
}

/// Verifies `envelope` as initial root metadata with both fake algorithms.
pub fn verify(envelope: &str) -> Result<VerifiedRoot, TrustError> {
    with_fake_algorithms(|algorithms| verify_root(envelope.as_bytes(), algorithms, &AwsLcSha256))
}

/// Verifies `envelope` as the rotation of `trusted` to its next root metadata with both fake
/// algorithms.
pub fn rotate(trusted: &VerifiedRoot, envelope: &str) -> Result<VerifiedRoot, TrustError> {
    with_fake_algorithms(|algorithms| trusted.rotate(envelope.as_bytes(), algorithms, &AwsLcSha256))
}

/// Runs `verification` with both fake algorithms.
pub fn with_fake_algorithms<T>(verification: impl FnOnce(&[&dyn SignatureAlgorithm]) -> T) -> T {
    let ed25519 = FakeSignatureAlgorithm::ed25519();
    let ml_dsa_65 = FakeSignatureAlgorithm::ml_dsa_65();
    verification(&[&ed25519, &ml_dsa_65])
}
