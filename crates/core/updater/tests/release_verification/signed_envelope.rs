// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Signed envelopes: the payload types of root metadata, the release
//! manifest and the timestamp, envelopes carrying a payload text signed with both fake algorithms
//! by a threshold of the keys of one or several key sets or carrying no signature, an envelope
//! whose payload was altered after signing, and the fake algorithms that verify them.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::SignatureAlgorithm;
use serde_json::{Value, json};

use crate::fake_signature_algorithm::FakeSignatureAlgorithm;
use crate::signing_key_set::SigningKeySet;

pub const ROOT_PAYLOAD_TYPE: &str = "application/vnd.nolishido.root+json";
pub const RELEASE_MANIFEST_PAYLOAD_TYPE: &str = "application/vnd.nolishido.release-manifest+json";
pub const TIMESTAMP_PAYLOAD_TYPE: &str = "application/vnd.nolishido.timestamp+json";

/// An envelope of `payload_type` carrying the text `payload` as is, signed with both algorithms by
/// a threshold of the keys of `signer`.
pub fn signed_by(signer: &SigningKeySet, payload_type: &str, payload: &str) -> Value {
    signed_by_each(&[signer], payload_type, payload)
}

/// An envelope of `payload_type` carrying the text `payload` as is, signed with both algorithms by
/// a threshold of the keys of each of `signers`.
pub fn signed_by_each(signers: &[&SigningKeySet], payload_type: &str, payload: &str) -> Value {
    let signatures: Vec<Value> = signers
        .iter()
        .flat_map(|signer| signer.threshold_signers())
        .flat_map(|key| key.hybrid_entries(payload_type, payload.as_bytes()))
        .collect();
    envelope(payload_type, payload, &signatures)
}

/// `signed` with its payload replaced by the text `payload`, its payload type and signatures kept:
/// an envelope altered after signing.
pub fn with_payload(signed: &Value, payload: &str) -> Value {
    let mut altered = signed.clone();
    if let Some(members) = altered.as_object_mut() {
        members.insert(
            "payload".to_owned(),
            Value::String(STANDARD.encode(payload.as_bytes())),
        );
    }
    altered
}

/// An envelope of `payload_type` carrying the text `payload` as is, with no signature.
pub fn unsigned(payload_type: &str, payload: &str) -> Value {
    envelope(payload_type, payload, &[])
}

/// Runs `verification` with both fake algorithms.
pub fn with_fake_algorithms<T>(verification: impl FnOnce(&[&dyn SignatureAlgorithm]) -> T) -> T {
    let ed25519 = FakeSignatureAlgorithm::ed25519();
    let ml_dsa_65 = FakeSignatureAlgorithm::ml_dsa_65();
    verification(&[&ed25519, &ml_dsa_65])
}

fn envelope(payload_type: &str, payload: &str, signatures: &[Value]) -> Value {
    json!({
        "payloadType": payload_type,
        "payload": STANDARD.encode(payload.as_bytes()),
        "signatures": signatures,
    })
}
