// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The Nolishido root of the scenarios: root metadata version 1 delegating the six roles of a
//! primary root, each of distinct seeded keys, signed by its `root` keys, verified through
//! `verify_root` and made the primary root of the list of trust roots.

use nolishido_trust::{AwsLcSha256, TrustError, TrustRoots, verify_root};
use serde_json::{Map, Value, json};

use crate::signed_envelope::{ROOT_PAYLOAD_TYPE, signed_text_by, with_fake_algorithms};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_ONE};

/// The `expires_at` of the root metadata, the publishers list and the registry index.
pub const METADATA_EXPIRES_AT: u64 = 1_893_456_000;
const ROOT_VERSION: u64 = 1;

/// The keys of the six roles of the Nolishido root.
pub struct NolishidoRoles {
    root: SigningKeySet,
    pub publishers: SigningKeySet,
    pub registry: SigningKeySet,
    release: SigningKeySet,
    licence: SigningKeySet,
    timestamp: SigningKeySet,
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

    /// The list of trust roots holding only the Nolishido root: its root metadata, signed by its
    /// `root` keys and verified, as the primary root.
    pub fn trust_roots(&self) -> Result<TrustRoots, TrustError> {
        let envelope = signed_text_by(&self.root, ROOT_PAYLOAD_TYPE, &self.payload().to_string());
        let root = with_fake_algorithms(|algorithms| {
            verify_root(envelope.as_bytes(), algorithms, &AwsLcSha256)
        })?;
        TrustRoots::new(root)
    }

    /// Root metadata version 1 delegating the six roles, with no `registry_url`.
    pub fn payload(&self) -> Value {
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
            "version": ROOT_VERSION,
            "expires_at": METADATA_EXPIRES_AT,
            "roles": roles,
        })
    }
}
