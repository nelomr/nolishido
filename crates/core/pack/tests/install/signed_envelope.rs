// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Signed envelopes (design.md "Formats"): the payload types of the trust metadata and of packs,
//! envelopes carrying a payload text signed with both fake algorithms by a threshold of the keys
//! of a key set, and the fake algorithms that verify them.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::SignatureAlgorithm;
use serde_json::{Value, json};

use crate::fake_signature_algorithm::FakeSignatureAlgorithm;
use crate::signing_key_set::SigningKeySet;

pub const ROOT_PAYLOAD_TYPE: &str = "application/vnd.nolishido.root+json";
pub const PUBLISHERS_LIST_PAYLOAD_TYPE: &str = "application/vnd.nolishido.publishers-list+json";
pub const REGISTRY_INDEX_PAYLOAD_TYPE: &str = "application/vnd.nolishido.registry-index+json";
pub const PACK_PAYLOAD_TYPE: &str = "application/vnd.nolishido.pack+json";

/// An envelope of `payload_type` carrying the text `payload` as is, whatever its form, signed
/// with both algorithms by a threshold of the keys of `signer`.
pub fn signed_text_by(signer: &SigningKeySet, payload_type: &str, payload: &str) -> String {
    let signatures: Vec<Value> = signer
        .threshold_signers()
        .flat_map(|key| key.hybrid_entries(payload_type, payload.as_bytes()))
        .collect();
    json!({
        "payloadType": payload_type,
        "payload": STANDARD.encode(payload.as_bytes()),
        "signatures": signatures,
    })
    .to_string()
}

/// Runs `verification` with both fake algorithms.
pub fn with_fake_algorithms<T>(verification: impl FnOnce(&[&dyn SignatureAlgorithm]) -> T) -> T {
    let ed25519 = FakeSignatureAlgorithm::ed25519();
    let ml_dsa_65 = FakeSignatureAlgorithm::ml_dsa_65();
    verification(&[&ed25519, &ml_dsa_65])
}
