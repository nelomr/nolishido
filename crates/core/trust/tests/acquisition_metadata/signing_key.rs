// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Signing keys of root metadata roles and of publishers: each has fake Ed25519 and ML-DSA-65
//! public keys filled with its seed and declares the key id computed from them (design.md "Key
//! id"), is listed in a role of the root metadata or in a publisher of the publishers list, and
//! signs envelopes with the fake algorithms.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{
    AlgorithmId, KeyId, RoleKey, SignatureAlgorithm as _, pre_authentication_encoding,
};
use serde_json::{Value, json};

use crate::computed_key_id::computed_key_id;
use crate::fake_signature_algorithm::FakeSignatureAlgorithm;

const ML_DSA_65_PUBLIC_KEY_LEN: usize = 1952;

pub struct SigningKey {
    id: String,
    ed25519: Vec<u8>,
    ml_dsa_65: Vec<u8>,
}

impl SigningKey {
    /// A key whose public keys are filled with `seed`, so keys of distinct seeds differ, declaring
    /// the key id computed from them. `seed` is never 0x00, so the Ed25519 key is not on the
    /// small-order blocklist.
    pub fn new(seed: u8) -> Self {
        let ed25519 = vec![seed; 32];
        let ml_dsa_65 = vec![seed; ML_DSA_65_PUBLIC_KEY_LEN];
        Self {
            id: computed_key_id(&ed25519, &ml_dsa_65),
            ed25519,
            ml_dsa_65,
        }
    }

    /// This key declaring `id` in place of the key id computed from its public keys, in the
    /// listing and in its signature entries.
    pub fn declaring(self, id: String) -> Self {
        Self { id, ..self }
    }

    /// The key id this key declares.
    pub fn declared_id(&self) -> &str {
        &self.id
    }

    pub fn role_key(&self) -> RoleKey {
        RoleKey::new(
            KeyId::new(self.id.clone()),
            self.ed25519.clone(),
            self.ml_dsa_65.clone(),
        )
    }

    /// This key as a role of the root metadata or a publisher of the publishers list lists it.
    pub fn listed(&self) -> Value {
        json!({
            "keyid": self.id,
            "ed25519": STANDARD.encode(&self.ed25519),
            "ml_dsa_65": STANDARD.encode(&self.ml_dsa_65),
        })
    }

    fn public_key(&self, algorithm: &FakeSignatureAlgorithm) -> &[u8] {
        match algorithm.id() {
            AlgorithmId::Ed25519 => &self.ed25519,
            AlgorithmId::MlDsa65 => &self.ml_dsa_65,
        }
    }

    fn signed_entry(&self, algorithm: &FakeSignatureAlgorithm, pae: &[u8]) -> Value {
        json!({
            "alg": algorithm.wire_id(),
            "keyid": self.id,
            "sig": STANDARD.encode(algorithm.sign(self.public_key(algorithm), pae)),
        })
    }

    /// The valid Ed25519 and ML-DSA-65 entries of this key over an envelope of `payload_type`
    /// carrying `payload`.
    pub fn hybrid_entries(&self, payload_type: &str, payload: &[u8]) -> [Value; 2] {
        let pae = pre_authentication_encoding(payload_type, payload);
        [
            self.signed_entry(&FakeSignatureAlgorithm::ed25519(), &pae),
            self.signed_entry(&FakeSignatureAlgorithm::ml_dsa_65(), &pae),
        ]
    }
}
