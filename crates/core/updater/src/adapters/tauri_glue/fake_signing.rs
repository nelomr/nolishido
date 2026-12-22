// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Envelopes signed by the key of a seed with both fake algorithms, the role that lists that key, and
//! the fake algorithms that verify them. The key ids are computed here from the label and each public
//! key prefixed with its length.

use std::fmt::Write as _;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{
    AlgorithmId, AwsLcSha256, Digest as _, SignatureAlgorithm, pre_authentication_encoding,
};
use serde_json::{Value, json};

const ED25519: FakeAlgorithm = FakeAlgorithm {
    id: AlgorithmId::Ed25519,
    wire_id: "ed25519",
    key_length: 32,
};

const ML_DSA_65: FakeAlgorithm = FakeAlgorithm {
    id: AlgorithmId::MlDsa65,
    wire_id: "ml-dsa-65",
    key_length: 1_952,
};

/// The algorithms that verify the envelopes of [`signed_envelope`].
pub(super) const FAKE_ALGORITHMS: &[&dyn SignatureAlgorithm] = &[&ED25519, &ML_DSA_65];

/// An algorithm whose only valid signature is the SHA-256 of its name, the public key and the
/// message.
struct FakeAlgorithm {
    id: AlgorithmId,
    wire_id: &'static str,
    key_length: usize,
}

impl FakeAlgorithm {
    /// The public key filled with `seed`.
    fn public_key(&self, seed: u8) -> Vec<u8> {
        vec![seed; self.key_length]
    }

    fn sign(&self, public_key: &[u8], message: &[u8]) -> [u8; 32] {
        sha256(&[self.wire_id.as_bytes(), public_key, message].concat())
    }
}

impl SignatureAlgorithm for FakeAlgorithm {
    fn id(&self) -> AlgorithmId {
        self.id
    }

    fn verify(&self, public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
        signature == self.sign(public_key, message)
    }
}

/// The envelope of `payload_type` that carries the text of `payload`, signed by the key of `seed`.
pub(super) fn signed_envelope(seed: u8, payload_type: &str, payload: &Value) -> Value {
    let payload = payload.to_string();
    let message = pre_authentication_encoding(payload_type, payload.as_bytes());
    let signatures = [ED25519, ML_DSA_65].map(|algorithm| {
        json!({
            "alg": algorithm.wire_id,
            "keyid": key_id(seed),
            "sig": STANDARD.encode(algorithm.sign(&algorithm.public_key(seed), &message)),
        })
    });
    json!({
        "payloadType": payload_type,
        "payload": STANDARD.encode(payload),
        "signatures": signatures,
    })
}

/// A role as root metadata lists it, with the key of `seed` and a threshold of one.
pub(super) fn listed_role(seed: u8) -> Value {
    json!({
        "keys": [{
            "keyid": key_id(seed),
            "ed25519": STANDARD.encode(ED25519.public_key(seed)),
            "ml_dsa_65": STANDARD.encode(ML_DSA_65.public_key(seed)),
        }],
        "threshold": 1,
    })
}

/// The key id of the key of `seed`, as lowercase hex.
fn key_id(seed: u8) -> String {
    let mut input = b"nolishido-key-id-v1".to_vec();
    for key in [ED25519.public_key(seed), ML_DSA_65.public_key(seed)] {
        let length = u64::try_from(key.len()).expect("the length of a key");
        input.extend_from_slice(&length.to_be_bytes());
        input.extend_from_slice(&key);
    }
    sha256_hex(&input)
}

/// The SHA-256 of `data`, as lowercase hex.
pub(super) fn sha256_hex(data: &[u8]) -> String {
    sha256(data).iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

fn sha256(data: &[u8]) -> [u8; 32] {
    AwsLcSha256.sha256(data).expect("the SHA-256 of the data")
}
