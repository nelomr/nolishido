// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One hybrid role key whose Ed25519 and ML-DSA-65 key pairs are generated at test time with
//! `aws-lc-rs`, the signature entries it makes over an envelope's pre-authentication encoding,
//! and the verification of an envelope against a role of that key alone, threshold 1, with the
//! crate's `aws-lc-rs` adapters.

use std::num::NonZeroU32;

use aws_lc_rs::error::Unspecified;
use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair as _, ML_DSA_65_SIGNING, PqdsaKeyPair};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{
    AwsLcEd25519, AwsLcMlDsa65, KeyId, RoleKey, RoleKeys, SignatureAlgorithm, TrustError,
    VerifiedEnvelope, verify_envelope,
};
use serde_json::{Value, json};

use crate::dsse_pae::dsse_v1_pae;
use crate::one_key_role::{PACK_PAYLOAD_TYPE, PAYLOAD};

fn key_id() -> String {
    "cd".repeat(32)
}

fn signature_entry(wire_id: &str, signature: &[u8]) -> Value {
    json!({
        "alg": wire_id,
        "keyid": key_id(),
        "sig": STANDARD.encode(signature),
    })
}

fn ml_dsa_65_signature(key_pair: &PqdsaKeyPair, message: &[u8]) -> Result<Vec<u8>, Unspecified> {
    let mut signature = vec![0; ML_DSA_65_SIGNING.signature_len()];
    let length = key_pair.sign(message, &mut signature)?;
    signature.truncate(length);
    Ok(signature)
}

pub struct GeneratedHybridKey {
    role: RoleKeys,
    ed25519_entry: Value,
    ml_dsa_65_entry: Value,
    invalid_ml_dsa_65_entry: Value,
}

impl GeneratedHybridKey {
    /// Generates the key's two key pairs and signs the envelope's pre-authentication encoding
    /// with each.
    pub fn generate() -> Result<Self, Unspecified> {
        let ed25519 = Ed25519KeyPair::generate()?;
        let ml_dsa_65 = PqdsaKeyPair::generate(&ML_DSA_65_SIGNING)?;
        let pae = dsse_v1_pae(PACK_PAYLOAD_TYPE, PAYLOAD);
        let ml_dsa_65_signature = ml_dsa_65_signature(&ml_dsa_65, &pae)?;
        let mut flipped = ml_dsa_65_signature.clone();
        flipped[0] ^= 0x01;
        let key = RoleKey::new(
            KeyId::new(key_id()),
            ed25519.public_key().as_ref().to_vec(),
            ml_dsa_65.public_key().as_ref().to_vec(),
        );
        Ok(Self {
            role: RoleKeys::new(vec![key], NonZeroU32::MIN),
            ed25519_entry: signature_entry("ed25519", ed25519.sign(&pae).as_ref()),
            ml_dsa_65_entry: signature_entry("ml-dsa-65", &ml_dsa_65_signature),
            invalid_ml_dsa_65_entry: signature_entry("ml-dsa-65", &flipped),
        })
    }

    /// A valid Ed25519 signature entry of this key over the envelope.
    pub fn ed25519_entry(&self) -> Value {
        self.ed25519_entry.clone()
    }

    /// A valid ML-DSA-65 signature entry of this key over the envelope.
    pub fn ml_dsa_65_entry(&self) -> Value {
        self.ml_dsa_65_entry.clone()
    }

    /// An ML-DSA-65 entry of this key whose signature has one flipped bit, so it is invalid.
    pub fn invalid_ml_dsa_65_entry(&self) -> Value {
        self.invalid_ml_dsa_65_entry.clone()
    }

    /// Verifies the envelope carrying `signatures` against the role of this key alone,
    /// threshold 1, with the `aws-lc-rs` adapters.
    pub fn verify(&self, signatures: &[Value]) -> Result<VerifiedEnvelope, TrustError> {
        let envelope = json!({
            "payloadType": PACK_PAYLOAD_TYPE,
            "payload": STANDARD.encode(PAYLOAD),
            "signatures": signatures,
        })
        .to_string();
        let algorithms: [&dyn SignatureAlgorithm; 2] = [&AwsLcEd25519, &AwsLcMlDsa65];
        verify_envelope(envelope.as_bytes(), &self.role, &algorithms)
    }
}
