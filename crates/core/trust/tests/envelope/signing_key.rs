// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Signing keys for roles of several keys: each has a key id and fake Ed25519 and ML-DSA-65
//! public keys, signs envelope entries with the fake algorithms, and joins roles. Envelopes carry
//! the pack payload and are verified with both fake algorithms.

use std::num::NonZeroU32;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{
    AlgorithmId, KeyId, RoleKey, RoleKeys, SignatureAlgorithm, TrustError, VerifiedEnvelope,
    verify_envelope,
};
use serde_json::{Value, json};

use crate::dsse_pae::dsse_v1_pae;
use crate::fake_signature_algorithm::FakeSignatureAlgorithm;
use crate::one_key_role::{PACK_PAYLOAD_TYPE, PAYLOAD};

pub const THRESHOLD_ONE: NonZeroU32 = NonZeroU32::MIN;
pub const THRESHOLD_TWO: NonZeroU32 = NonZeroU32::MIN.saturating_add(1);

/// An `alg` this build does not know.
pub const UNKNOWN_ALGORITHM: &str = "unknown-algorithm";

const ML_DSA_65_PUBLIC_KEY_LEN: usize = 1952;

pub struct SigningKey {
    id: String,
    ed25519: Vec<u8>,
    ml_dsa_65: Vec<u8>,
}

impl SigningKey {
    /// A key whose id and public keys are filled with `seed`, so keys of distinct seeds differ.
    /// `seed` is never 0x00, so the Ed25519 key is not on the small-order blocklist.
    pub fn new(seed: u8) -> Self {
        Self {
            id: format!("{seed:02x}").repeat(32),
            ed25519: vec![seed; 32],
            ml_dsa_65: vec![seed; ML_DSA_65_PUBLIC_KEY_LEN],
        }
    }

    pub fn role_key(&self) -> RoleKey {
        RoleKey::new(
            KeyId::new(self.id.clone()),
            self.ed25519.clone(),
            self.ml_dsa_65.clone(),
        )
    }

    fn public_key(&self, algorithm: &FakeSignatureAlgorithm) -> &[u8] {
        match algorithm.id() {
            AlgorithmId::Ed25519 => &self.ed25519,
            AlgorithmId::MlDsa65 => &self.ml_dsa_65,
            _ => &[],
        }
    }

    /// The signature `algorithm` accepts for this key over the pack envelope.
    pub fn signature(&self, algorithm: &FakeSignatureAlgorithm) -> Vec<u8> {
        let pae = dsse_v1_pae(PACK_PAYLOAD_TYPE, PAYLOAD);
        algorithm.sign(self.public_key(algorithm), &pae)
    }

    /// An entry of this key's id with `alg` and `signature`.
    pub fn entry(&self, alg: &str, signature: &[u8]) -> Value {
        json!({
            "alg": alg,
            "keyid": self.id,
            "sig": STANDARD.encode(signature),
        })
    }

    /// The valid entry of this key for `algorithm`.
    pub fn signed_entry(&self, algorithm: &FakeSignatureAlgorithm) -> Value {
        self.entry(algorithm.wire_id(), &self.signature(algorithm))
    }

    /// The valid Ed25519 and ML-DSA-65 entries of this key.
    pub fn hybrid_entries(&self) -> [Value; 2] {
        [
            self.signed_entry(&FakeSignatureAlgorithm::ed25519()),
            self.signed_entry(&FakeSignatureAlgorithm::ml_dsa_65()),
        ]
    }
}

/// A role of `keys` with `threshold`.
pub fn role(keys: &[&SigningKey], threshold: NonZeroU32) -> RoleKeys {
    RoleKeys::new(keys.iter().map(|key| key.role_key()).collect(), threshold)
}

/// Verifies the pack envelope holding `signatures` against `role` with both fake algorithms.
pub fn verify_for(role: &RoleKeys, signatures: &[Value]) -> Result<VerifiedEnvelope, TrustError> {
    let envelope = json!({
        "payloadType": PACK_PAYLOAD_TYPE,
        "payload": STANDARD.encode(PAYLOAD),
        "signatures": signatures,
    })
    .to_string();
    let ed25519 = FakeSignatureAlgorithm::ed25519();
    let ml_dsa_65 = FakeSignatureAlgorithm::ml_dsa_65();
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&ed25519, &ml_dsa_65];
    verify_envelope(envelope.as_bytes(), role, &algorithms)
}

/// Whether `result` accepted the pack envelope with its payload type and payload.
pub fn accepted_with_payload(result: &Result<VerifiedEnvelope, TrustError>) -> bool {
    result.as_ref().is_ok_and(|verified| {
        verified.payload_type() == PACK_PAYLOAD_TYPE && verified.payload() == PAYLOAD
    })
}
