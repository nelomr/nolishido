// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Another trust root of the scenarios, of the shape a third-party root must have (G16): root
//! metadata version 1 delegating only the `root`, `publishers` and `registry` roles, each of one
//! seeded key distinct from every Nolishido root and publisher key, threshold 1, with an HTTPS
//! `registry_url`; signed by its `root` keys and verified on its own.

use nolishido_trust::{AwsLcSha256, TrustError, VerifiedRoot, verify_root};
use serde_json::{Map, Value, json};

use crate::signed_envelope::{ROOT_PAYLOAD_TYPE, signed_text_by, with_fake_algorithms};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_ONE};
use crate::trusted_root::METADATA_EXPIRES_AT;

/// The HTTPS registry location of the other trust root.
const REGISTRY_URL: &str = "https://registry.example.org/";
const ROOT_VERSION: u64 = 1;

/// The keys of the three roles of the other trust root.
pub struct OtherRootRoles {
    root: SigningKeySet,
    pub publishers: SigningKeySet,
    pub registry: SigningKeySet,
}

impl OtherRootRoles {
    /// One key per role, threshold 1, each of a seed no Nolishido root or publisher key uses.
    pub fn seeded() -> Self {
        Self {
            root: SigningKeySet::new(&[0x61], THRESHOLD_ONE),
            publishers: SigningKeySet::new(&[0x62], THRESHOLD_ONE),
            registry: SigningKeySet::new(&[0x63], THRESHOLD_ONE),
        }
    }

    /// The root metadata envelope of the other trust root, signed by its `root` keys.
    pub fn envelope(&self) -> String {
        signed_text_by(&self.root, ROOT_PAYLOAD_TYPE, &self.payload().to_string())
    }

    /// The root metadata of the other trust root, verified on its own.
    pub fn verified(&self) -> Result<VerifiedRoot, TrustError> {
        let envelope = self.envelope();
        with_fake_algorithms(|algorithms| {
            verify_root(envelope.as_bytes(), algorithms, &AwsLcSha256)
        })
    }

    /// Root metadata version 1 delegating the three roles, with the registry location.
    fn payload(&self) -> Value {
        let roles: Map<String, Value> = [
            ("root", &self.root),
            ("publishers", &self.publishers),
            ("registry", &self.registry),
        ]
        .into_iter()
        .map(|(name, set)| (name.to_owned(), Value::Object(set.listed())))
        .collect();
        json!({
            "version": ROOT_VERSION,
            "expires_at": METADATA_EXPIRES_AT,
            "registry_url": REGISTRY_URL,
            "roles": roles,
        })
    }
}
