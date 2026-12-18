// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Computed key ids match the golden vectors": each pair of `key_id.json` gives its
//! expected key id through `KeyId::compute` with the real `AwsLcSha256`, and root metadata whose
//! only `root` key is that pair, declaring the expected key id, is accepted by `verify_root`.

use std::collections::HashSet;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{
    AwsLcSha256, KeyId, SignatureAlgorithm, pre_authentication_encoding, verify_root,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::fake_signature_algorithm::FakeSignatureAlgorithm;
use crate::lowercase_hex::bytes_from_hex;

pub const KEY_ID_VECTORS: &str = include_str!("../golden/key_id.json");
const ROOT_PAYLOAD_TYPE: &str = "application/vnd.nolishido.root+json";
const ROOT_EXPIRES_AT: u64 = 1_893_456_000;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyIdVectors {
    pub cases: Vec<KeyIdCase>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyIdCase {
    pub id: String,
    pub ed25519_hex: String,
    pub ml_dsa_65_hex: String,
    pub key_id: String,
}

/// An envelope of root metadata version 1 whose only role is `root`: the one key (`ed25519`,
/// `ml_dsa_65`) declaring `key_id`, threshold 1, signed by that key with both fake algorithms.
fn single_key_root(ed25519: &[u8], ml_dsa_65: &[u8], key_id: &str) -> String {
    let payload = json!({
        "version": 1,
        "expires_at": ROOT_EXPIRES_AT,
        "roles": {
            "root": {
                "keys": [{
                    "keyid": key_id,
                    "ed25519": STANDARD.encode(ed25519),
                    "ml_dsa_65": STANDARD.encode(ml_dsa_65),
                }],
                "threshold": 1,
            },
        },
    })
    .to_string();
    let pae = pre_authentication_encoding(ROOT_PAYLOAD_TYPE, payload.as_bytes());
    let signatures: Vec<Value> = [
        (FakeSignatureAlgorithm::ed25519(), ed25519),
        (FakeSignatureAlgorithm::ml_dsa_65(), ml_dsa_65),
    ]
    .iter()
    .map(|(algorithm, public_key)| {
        json!({
            "alg": algorithm.wire_id(),
            "keyid": key_id,
            "sig": STANDARD.encode(algorithm.sign(public_key, &pae)),
        })
    })
    .collect();
    json!({
        "payloadType": ROOT_PAYLOAD_TYPE,
        "payload": STANDARD.encode(payload.as_bytes()),
        "signatures": signatures,
    })
    .to_string()
}

/// The mismatches of `case`: its computed key id against its expected one, and the verification
/// of root metadata whose only `root` key is its pair, declaring its expected key id.
fn case_mismatches(case: &KeyIdCase) -> Vec<String> {
    let keys = bytes_from_hex(&case.ed25519_hex).and_then(|ed25519| {
        bytes_from_hex(&case.ml_dsa_65_hex).map(|ml_dsa_65| (ed25519, ml_dsa_65))
    });
    let Ok((ed25519, ml_dsa_65)) = keys else {
        return vec![format!("case {}: {keys:?}", case.id)];
    };
    let mut mismatches = Vec::new();
    let computed = KeyId::compute(&ed25519, &ml_dsa_65, &AwsLcSha256);
    if computed.as_ref().ok() != Some(&KeyId::new(case.key_id.clone())) {
        mismatches.push(format!(
            "case {}: expected key id {}, computed {computed:?}",
            case.id, case.key_id
        ));
    }
    let fake_ed25519 = FakeSignatureAlgorithm::ed25519();
    let fake_ml_dsa_65 = FakeSignatureAlgorithm::ml_dsa_65();
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&fake_ed25519, &fake_ml_dsa_65];
    let envelope = single_key_root(&ed25519, &ml_dsa_65, &case.key_id);
    if let Err(error) = verify_root(envelope.as_bytes(), &algorithms, &AwsLcSha256) {
        mismatches.push(format!(
            "case {}: root metadata declaring the expected key id refused: {error:?}",
            case.id
        ));
    }
    mismatches
}

#[test]
fn computed_key_ids_match_the_golden_vectors() {
    let vectors: KeyIdVectors =
        serde_json::from_str(KEY_ID_VECTORS).expect("key_id.json holds only known members");
    assert!(!vectors.cases.is_empty(), "key_id.json holds no case");
    let mut ids = HashSet::new();
    let mut mismatches = Vec::new();

    for case in &vectors.cases {
        assert!(
            ids.insert(case.id.as_str()),
            "duplicate case id {}",
            case.id
        );
        mismatches.extend(case_mismatches(case));
    }

    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
