// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Trust root ids match the golden vectors": each case of `root_id.json` names the
//! `key_id.json` pairs its `root` role holds, in the order listed, and the `root` threshold; root
//! metadata whose `root` role lists those pairs with that threshold is accepted by `verify_root`
//! with the expected trust root id, and `TrustRootId::compute` with the real `AwsLcSha256` gives
//! the same id from their key ids and the threshold.

use std::collections::{HashMap, HashSet};
use std::num::NonZeroU32;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{
    AwsLcSha256, KeyId, SignatureAlgorithm, TrustRootId, pre_authentication_encoding, verify_root,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::fake_signature_algorithm::FakeSignatureAlgorithm;
use crate::key_id_vectors::{KEY_ID_VECTORS, KeyIdCase, KeyIdVectors};
use crate::lowercase_hex::bytes_from_hex;

const ROOT_ID_VECTORS: &str = include_str!("../golden/root_id.json");
const ROOT_PAYLOAD_TYPE: &str = "application/vnd.nolishido.root+json";
const ROOT_EXPIRES_AT: u64 = 1_893_456_000;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RootIdVectors {
    cases: Vec<RootIdCase>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RootIdCase {
    id: String,
    key_cases: Vec<String>,
    threshold: NonZeroU32,
    root_id: String,
}

/// One key of a `root` role: its declared key id and raw public keys.
struct RootKey {
    key_id: String,
    ed25519: Vec<u8>,
    ml_dsa_65: Vec<u8>,
}

impl RootKey {
    fn from_case(case: &KeyIdCase) -> Result<Self, String> {
        Ok(Self {
            key_id: case.key_id.clone(),
            ed25519: bytes_from_hex(&case.ed25519_hex)?,
            ml_dsa_65: bytes_from_hex(&case.ml_dsa_65_hex)?,
        })
    }

    fn listed(&self) -> Value {
        json!({
            "keyid": self.key_id,
            "ed25519": STANDARD.encode(&self.ed25519),
            "ml_dsa_65": STANDARD.encode(&self.ml_dsa_65),
        })
    }

    fn hybrid_entries(&self, pae: &[u8]) -> Vec<Value> {
        [
            (FakeSignatureAlgorithm::ed25519(), &self.ed25519),
            (FakeSignatureAlgorithm::ml_dsa_65(), &self.ml_dsa_65),
        ]
        .iter()
        .map(|(algorithm, public_key)| {
            json!({
                "alg": algorithm.wire_id(),
                "keyid": self.key_id,
                "sig": STANDARD.encode(algorithm.sign(public_key, pae)),
            })
        })
        .collect()
    }
}

/// An envelope of root metadata version 1 whose only role is `root`: `keys` in the order given
/// (repeats included) with `threshold`, signed by each distinct key with both fake algorithms.
fn root_of_keys(keys: &[&RootKey], threshold: NonZeroU32) -> String {
    let listed: Vec<Value> = keys.iter().map(|key| key.listed()).collect();
    let payload = json!({
        "version": 1,
        "expires_at": ROOT_EXPIRES_AT,
        "roles": {
            "root": {
                "keys": listed,
                "threshold": threshold.get(),
            },
        },
    })
    .to_string();
    let pae = pre_authentication_encoding(ROOT_PAYLOAD_TYPE, payload.as_bytes());
    let mut signers = HashSet::new();
    let signatures: Vec<Value> = keys
        .iter()
        .filter(|key| signers.insert(key.key_id.as_str()))
        .flat_map(|key| key.hybrid_entries(&pae))
        .collect();
    json!({
        "payloadType": ROOT_PAYLOAD_TYPE,
        "payload": STANDARD.encode(payload.as_bytes()),
        "signatures": signatures,
    })
    .to_string()
}

/// The mismatches of `case`: the trust root id computed from the key ids of its keys, and the
/// trust root id of the verified root metadata listing its keys, each against its expected id.
fn case_mismatches(case: &RootIdCase, keys: &HashMap<&str, RootKey>) -> Vec<String> {
    let listed: Option<Vec<&RootKey>> = case
        .key_cases
        .iter()
        .map(|key_case| keys.get(key_case.as_str()))
        .collect();
    let Some(listed) = listed else {
        return vec![format!(
            "case {}: a key case is not in key_id.json",
            case.id
        )];
    };
    let mut mismatches = Vec::new();
    let key_ids: Vec<KeyId> = listed
        .iter()
        .map(|key| KeyId::new(key.key_id.clone()))
        .collect();
    let computed = TrustRootId::compute(&key_ids, case.threshold, &AwsLcSha256);
    if computed.as_ref().ok().map(TrustRootId::as_str) != Some(case.root_id.as_str()) {
        mismatches.push(format!(
            "case {}: expected trust root id {}, computed {computed:?}",
            case.id, case.root_id
        ));
    }
    let fake_ed25519 = FakeSignatureAlgorithm::ed25519();
    let fake_ml_dsa_65 = FakeSignatureAlgorithm::ml_dsa_65();
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&fake_ed25519, &fake_ml_dsa_65];
    let envelope = root_of_keys(&listed, case.threshold);
    match verify_root(envelope.as_bytes(), &algorithms, &AwsLcSha256) {
        Ok(root) if root.id().as_str() == case.root_id => {}
        verified => mismatches.push(format!(
            "case {}: expected verified trust root id {}, got {:?}",
            case.id,
            case.root_id,
            verified.map(|root| root.id().clone())
        )),
    }
    mismatches
}

#[test]
fn trust_root_ids_match_the_golden_vectors() {
    let key_vectors: KeyIdVectors =
        serde_json::from_str(KEY_ID_VECTORS).expect("key_id.json holds only known members");
    let keys: HashMap<&str, RootKey> = key_vectors
        .cases
        .iter()
        .map(|case| {
            let key = RootKey::from_case(case)
                .unwrap_or_else(|error| panic!("key case {}: {error}", case.id));
            (case.id.as_str(), key)
        })
        .collect();
    let vectors: RootIdVectors =
        serde_json::from_str(ROOT_ID_VECTORS).expect("root_id.json holds only known members");
    assert!(!vectors.cases.is_empty(), "root_id.json holds no case");
    let mut ids = HashSet::new();
    let mut mismatches = Vec::new();

    for case in &vectors.cases {
        assert!(
            ids.insert(case.id.as_str()),
            "duplicate case id {}",
            case.id
        );
        mismatches.extend(case_mismatches(case, &keys));
    }

    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
