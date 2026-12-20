// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The Nolishido root of the scenarios: root metadata version 1 delegating the six roles of a
//! primary root, each of distinct seeded keys, signed by its `root` keys, verified through
//! `verify_root` and made the primary root of the list of trust roots. The root chain scenarios
//! also build later root metadata versions of these roles, signed by the `root` keys of the roles
//! they name.

use nolishido_trust::{AwsLcSha256, TrustError, TrustRoots, verify_root};
use serde_json::{Map, Value, json};

use crate::signed_envelope::{ROOT_PAYLOAD_TYPE, signed_by_each, with_fake_algorithms};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_ONE};

/// The `expires_at` of the root metadata, after every time the scenarios read.
pub const ROOT_EXPIRES_AT: u64 = 1_893_456_000;
const ROOT_VERSION: u64 = 1;

/// The keys of the six roles of the Nolishido root.
pub struct NolishidoRoles {
    root: SigningKeySet,
    publishers: SigningKeySet,
    pub registry: SigningKeySet,
    pub release: SigningKeySet,
    licence: SigningKeySet,
    pub timestamp: SigningKeySet,
}

impl NolishidoRoles {
    /// One key per role, threshold 1, each of a distinct seed.
    pub fn seeded() -> Self {
        Self {
            root: SigningKeySet::new(&[0x11], THRESHOLD_ONE),
            publishers: SigningKeySet::new(&[0x21], THRESHOLD_ONE),
            registry: SigningKeySet::new(&[0x31], THRESHOLD_ONE),
            release: SigningKeySet::new(&[0x41], THRESHOLD_ONE),
            licence: SigningKeySet::new(&[0x51], THRESHOLD_ONE),
            timestamp: SigningKeySet::new(&[0x56], THRESHOLD_ONE),
        }
    }

    /// One key per role, threshold 1, each of a distinct seed and none of the seeds of
    /// [`NolishidoRoles::seeded`]: the roles of another root.
    pub fn seeded_apart() -> Self {
        Self {
            root: SigningKeySet::new(&[0x12], THRESHOLD_ONE),
            publishers: SigningKeySet::new(&[0x22], THRESHOLD_ONE),
            registry: SigningKeySet::new(&[0x32], THRESHOLD_ONE),
            release: SigningKeySet::new(&[0x42], THRESHOLD_ONE),
            licence: SigningKeySet::new(&[0x52], THRESHOLD_ONE),
            timestamp: SigningKeySet::new(&[0x57], THRESHOLD_ONE),
        }
    }

    /// The roles of [`NolishidoRoles::seeded`] with new `root` and `release` keys, of seeds none of
    /// the other constructors use: the roles of a rotated Nolishido root that replaces its `root`
    /// and `release` keys and keeps the others.
    pub fn seeded_rotated() -> Self {
        Self {
            root: SigningKeySet::new(&[0x13], THRESHOLD_ONE),
            publishers: SigningKeySet::new(&[0x21], THRESHOLD_ONE),
            registry: SigningKeySet::new(&[0x31], THRESHOLD_ONE),
            release: SigningKeySet::new(&[0x43], THRESHOLD_ONE),
            licence: SigningKeySet::new(&[0x51], THRESHOLD_ONE),
            timestamp: SigningKeySet::new(&[0x56], THRESHOLD_ONE),
        }
    }

    /// The list of trust roots holding only the Nolishido root: its root metadata, signed by its
    /// `root` keys and verified, as the primary root.
    pub fn trust_roots(&self) -> Result<TrustRoots, TrustError> {
        self.trust_roots_expiring_at(ROOT_EXPIRES_AT)
    }

    /// The list of trust roots holding only the Nolishido root whose root metadata version 1
    /// expires at `expires_at`, signed by its `root` keys and verified, as the primary root.
    pub fn trust_roots_expiring_at(&self, expires_at: u64) -> Result<TrustRoots, TrustError> {
        let envelope = self.root_envelope(ROOT_VERSION, expires_at, &[self]);
        let root = with_fake_algorithms(|algorithms| {
            verify_root(envelope.to_string().as_bytes(), algorithms, &AwsLcSha256)
        })?;
        TrustRoots::new(root)
    }

    /// The embedded root: the envelope of root metadata version 1 of these roles, expiring at
    /// `ROOT_EXPIRES_AT`, signed by their `root` keys.
    pub fn embedded_root(&self) -> Value {
        self.root_envelope(ROOT_VERSION, ROOT_EXPIRES_AT, &[self])
    }

    /// The envelope of root metadata `version` of these roles, expiring at `expires_at`, signed by
    /// the `root` keys of each of `signers`.
    pub fn root_envelope(&self, version: u64, expires_at: u64, signers: &[&Self]) -> Value {
        let root_keys: Vec<&SigningKeySet> = signers.iter().map(|roles| &roles.root).collect();
        signed_by_each(
            &root_keys,
            ROOT_PAYLOAD_TYPE,
            &self.root_metadata(version, expires_at),
        )
    }

    /// The compact JSON text of root metadata `version` delegating the six roles, expiring at
    /// `expires_at`, with no `registry_url`.
    pub fn root_metadata(&self, version: u64, expires_at: u64) -> String {
        let roles: Map<String, Value> = [
            ("root", &self.root),
            ("publishers", &self.publishers),
            ("registry", &self.registry),
            ("release", &self.release),
            ("licence", &self.licence),
            ("timestamp", &self.timestamp),
        ]
        .into_iter()
        .map(|(name, set)| (name.to_owned(), Value::Object(set.listed())))
        .collect();
        json!({
            "version": version,
            "expires_at": expires_at,
            "roles": roles,
        })
        .to_string()
    }
}
