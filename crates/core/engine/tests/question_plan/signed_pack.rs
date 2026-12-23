// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A pack signed in the test and loaded through `verify_pack`. The publisher has two keys, made of
//! filler bytes, and one of them is enough; a signature of a key is the SHA-256 of the algorithm, the key and
//! the message, so it holds for no other text.

use std::collections::BTreeSet;
use std::num::NonZeroU32;
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_pack::{LoadRequest, PackError, VerifiedPack, verify_pack};
use nolishido_trust::{
    AlgorithmId, AwsLcSha256, Digest as _, KeyId, ModuleId, PackId, RoleKey, RoleKeys,
    SignatureAlgorithm, TrustError, Version, pre_authentication_encoding,
};
use serde_json::{Value, json};

const PACK_PAYLOAD_TYPE: &str = "application/vnd.nolishido.pack+json";

/// A key of the publisher.
pub struct PublisherKey {
    id: &'static str,
    ed25519: [u8; 32],
    ml_dsa_65: [u8; 1952],
}

/// The keys of the publisher. [`loaded`] signs with the first.
pub static PUBLISHER_KEYS: [PublisherKey; 2] = [
    PublisherKey {
        id: "sample-key",
        ed25519: [0xa1; 32],
        ml_dsa_65: [0xa2; 1952],
    },
    PublisherKey {
        id: "second-key",
        ed25519: [0xa3; 32],
        ml_dsa_65: [0xa4; 1952],
    },
];

struct FakeAlgorithm {
    id: AlgorithmId,
    wire_id: &'static str,
}

const ED25519: FakeAlgorithm = FakeAlgorithm {
    id: AlgorithmId::Ed25519,
    wire_id: "ed25519",
};
const ML_DSA_65: FakeAlgorithm = FakeAlgorithm {
    id: AlgorithmId::MlDsa65,
    wire_id: "ml-dsa-65",
};

impl FakeAlgorithm {
    /// The one signature of `message` that this algorithm accepts for `public_key`.
    fn sign(&self, public_key: &[u8], message: &[u8]) -> Result<[u8; 32], TrustError> {
        sha256(&[self.wire_id.as_bytes(), public_key, message].concat())
    }

    fn entry(&self, key_id: &str, public_key: &[u8], message: &[u8]) -> Result<Value, TrustError> {
        let signature = STANDARD.encode(self.sign(public_key, message)?);
        Ok(json!({ "alg": self.wire_id, "keyid": key_id, "sig": signature }))
    }
}

impl SignatureAlgorithm for FakeAlgorithm {
    fn id(&self) -> AlgorithmId {
        self.id
    }

    fn verify(&self, public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
        self.sign(public_key, message)
            .is_ok_and(|expected| signature == expected)
    }
}

fn sha256(data: &[u8]) -> Result<[u8; 32], TrustError> {
    AwsLcSha256
        .sha256(data)
        .map_err(|_| TrustError::DigestUnavailable)
}

/// The envelope that carries `payload`, signed by `key` with both algorithms.
fn signed_envelope(key: &PublisherKey, payload: &str) -> Result<String, TrustError> {
    let message = pre_authentication_encoding(PACK_PAYLOAD_TYPE, payload.as_bytes());
    Ok(json!({
        "payloadType": PACK_PAYLOAD_TYPE,
        "payload": STANDARD.encode(payload),
        "signatures": [
            ED25519.entry(key.id, &key.ed25519, &message)?,
            ML_DSA_65.entry(key.id, &key.ml_dsa_65, &message)?,
        ],
    })
    .to_string())
}

/// The pack of `manifest`, signed by its publisher and loaded with its own id, version and hash as its
/// record, in a build that says it has `modules`.
pub fn loaded(
    manifest: &Value,
    modules: &BTreeSet<ModuleId>,
) -> Result<Arc<VerifiedPack>, PackError> {
    loaded_signed_by(&PUBLISHER_KEYS[0], manifest, modules)
}

/// As [`loaded`], signed by `key`.
pub fn loaded_signed_by(
    key: &PublisherKey,
    manifest: &Value,
    modules: &BTreeSet<ModuleId>,
) -> Result<Arc<VerifiedPack>, PackError> {
    let envelope = signed_envelope(key, &manifest.to_string())?;
    let listed_keys = PUBLISHER_KEYS.iter().map(|key| {
        RoleKey::new(
            KeyId::new(key.id.to_owned()),
            key.ed25519.to_vec(),
            key.ml_dsa_65.to_vec(),
        )
    });
    let publisher_keys = RoleKeys::new(listed_keys.collect(), NonZeroU32::MIN);
    let request = LoadRequest::new(
        PackId::new(manifest["id"].as_str().unwrap_or_default().to_owned()),
        Version::new(manifest["version"].as_u64().unwrap_or_default()),
        sha256(envelope.as_bytes())?,
        envelope.as_bytes(),
        &publisher_keys,
    )
    .with_built_in_modules(modules);
    verify_pack(&request, &AwsLcSha256, &[&ED25519, &ML_DSA_65]).map(Arc::new)
}
