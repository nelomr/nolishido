// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A role with one key and threshold 1, envelopes correctly signed by that key with both fake
//! algorithms, and their verification against the role.

use std::num::NonZeroU32;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{
    KeyId, RoleKey, RoleKeys, SignatureAlgorithm, TrustError, VerifiedEnvelope, verify_envelope,
};
use serde_json::{Map, Value, json};

use crate::dsse_pae::dsse_v1_pae;
use crate::fake_signature_algorithm::FakeSignatureAlgorithm;

pub const PACK_PAYLOAD_TYPE: &str = "application/vnd.nolishido.pack+json";
pub const ROOT_PAYLOAD_TYPE: &str = "application/vnd.nolishido.root+json";
pub const PAYLOAD: &[u8] = br#"{"id":"example-pack","version":1}"#;

const ED25519_PUBLIC_KEY: [u8; 32] = [0x5a; 32];
const ML_DSA_65_PUBLIC_KEY_LEN: usize = 1952;
const ML_DSA_65_PUBLIC_KEY_BYTE: u8 = 0xa5;

fn key_id() -> String {
    "ab".repeat(32)
}

fn ml_dsa_65_public_key() -> Vec<u8> {
    vec![ML_DSA_65_PUBLIC_KEY_BYTE; ML_DSA_65_PUBLIC_KEY_LEN]
}

fn role() -> RoleKeys {
    let key = RoleKey::new(
        KeyId::new(key_id()),
        ED25519_PUBLIC_KEY.to_vec(),
        ml_dsa_65_public_key(),
    );
    RoleKeys::new(vec![key], NonZeroU32::MIN)
}

fn signature_entry(algorithm: &FakeSignatureAlgorithm, public_key: &[u8], pae: &[u8]) -> Value {
    json!({
        "alg": algorithm.wire_id(),
        "keyid": key_id(),
        "sig": STANDARD.encode(algorithm.sign(public_key, pae)),
    })
}

/// The members of an envelope of `payload_type` and `payload`, correctly signed by the role's
/// key with both algorithms.
pub fn signed_envelope(payload_type: &str, payload: &[u8]) -> Map<String, Value> {
    let pae = dsse_v1_pae(payload_type, payload);
    let signatures = vec![
        signature_entry(
            &FakeSignatureAlgorithm::ed25519(),
            &ED25519_PUBLIC_KEY,
            &pae,
        ),
        signature_entry(
            &FakeSignatureAlgorithm::ml_dsa_65(),
            &ml_dsa_65_public_key(),
            &pae,
        ),
    ];
    let mut members = Map::new();
    members.insert("payloadType".to_owned(), json!(payload_type));
    members.insert("payload".to_owned(), json!(STANDARD.encode(payload)));
    members.insert("signatures".to_owned(), Value::Array(signatures));
    members
}

/// Verifies the envelope made of `members` against the one-key role with both fake algorithms.
pub fn verify(members: Map<String, Value>) -> Result<VerifiedEnvelope, TrustError> {
    verify_value(&Value::Object(members))
}

/// Verifies the envelope given as the JSON value `envelope`, whatever its form, against the
/// one-key role with both fake algorithms.
pub fn verify_value(envelope: &Value) -> Result<VerifiedEnvelope, TrustError> {
    let envelope = envelope.to_string();
    let ed25519 = FakeSignatureAlgorithm::ed25519();
    let ml_dsa_65 = FakeSignatureAlgorithm::ml_dsa_65();
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&ed25519, &ml_dsa_65];
    verify_envelope(envelope.as_bytes(), &role(), &algorithms)
}
