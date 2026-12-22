// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "One signature per key and algorithm", with a role of one key and threshold 1.
//! Every envelope holds both valid signatures of that key, so a refusal can only come from the repeat.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{MalformedReason, SignatureAlgorithm, TrustError, verify_envelope};
use serde_json::json;

use crate::fake_signature_algorithm::FakeSignatureAlgorithm;
use crate::one_key_role::{PACK_PAYLOAD_TYPE, PAYLOAD};
use crate::signing_key::{
    SigningKey, THRESHOLD_ONE, UNKNOWN_ALGORITHM, accepted_with_payload, role, verify_for,
};
use crate::spy_signature_algorithm::SpySignatureAlgorithm;

#[test]
fn repeated_signature_is_refused() {
    let key = SigningKey::new(0x11);
    let publishers = role(&[&key], THRESHOLD_ONE);
    let ed25519 = SpySignatureAlgorithm::new(FakeSignatureAlgorithm::ed25519());
    let ml_dsa_65 = SpySignatureAlgorithm::new(FakeSignatureAlgorithm::ml_dsa_65());
    let envelope = json!({
        "payloadType": PACK_PAYLOAD_TYPE,
        "payload": STANDARD.encode(PAYLOAD),
        "signatures": [
            key.signed_entry(ml_dsa_65.fake()),
            key.signed_entry(ed25519.fake()),
            key.entry(ml_dsa_65.fake().wire_id(), b"another signature"),
        ],
    })
    .to_string();
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&ed25519, &ml_dsa_65];

    let result = verify_envelope(envelope.as_bytes(), &publishers, &algorithms);

    assert!(
        matches!(result, Err(TrustError::Malformed(MalformedReason::Shape))),
        "expected Malformed(Shape), got {result:?}"
    );
    assert!(
        ed25519.called_with().is_empty() && ml_dsa_65.called_with().is_empty(),
        "expected no call to either port, got {} to ed25519 and {} to ml-dsa-65",
        ed25519.called_with().len(),
        ml_dsa_65.called_with().len()
    );
}

#[test]
fn repeated_entry_of_an_unknown_algorithm_is_ignored() {
    let key = SigningKey::new(0x11);
    let publishers = role(&[&key], THRESHOLD_ONE);
    let unknown_entry = key.entry(
        UNKNOWN_ALGORITHM,
        &key.signature(&FakeSignatureAlgorithm::ml_dsa_65()),
    );
    let signatures = [key.hybrid_entries(), [unknown_entry.clone(), unknown_entry]].concat();

    let result = verify_for(&publishers, &signatures);

    assert!(
        accepted_with_payload(&result),
        "expected the envelope accepted with its payload, got {result:?}"
    );
}
