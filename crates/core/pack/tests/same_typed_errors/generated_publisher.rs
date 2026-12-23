// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A publisher whose Ed25519 and ML-DSA-65 key pairs are generated at test time with `aws-lc-rs`
//! (never committed), the pack envelopes it signs and their validation by `validate_pack`
//! against its raw public keys, threshold 1, with the `aws-lc-rs` adapters.

use aws_lc_rs::digest::{SHA256, digest};
use aws_lc_rs::error::Unspecified;
use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair as _, ML_DSA_65_SIGNING, PqdsaKeyPair};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_pack::{PackError, PublisherKeyPair, validate_pack};
use nolishido_trust::{
    AwsLcEd25519, AwsLcMlDsa65, AwsLcSha256, SignatureAlgorithm, pre_authentication_encoding,
};
use serde_json::json;

/// The payload type of a signed pack envelope.
const PACK_PAYLOAD_TYPE: &str = "application/vnd.nolishido.pack+json";

/// The domain separation label that opens the key id input.
const KEY_ID_LABEL: &[u8] = b"nolishido-key-id-v1";

pub struct GeneratedPublisher {
    ed25519: Ed25519KeyPair,
    ml_dsa_65: PqdsaKeyPair,
}

impl GeneratedPublisher {
    /// Generates the publisher's two key pairs.
    pub fn generate() -> Result<Self, Unspecified> {
        Ok(Self {
            ed25519: Ed25519KeyPair::generate()?,
            ml_dsa_65: PqdsaKeyPair::generate(&ML_DSA_65_SIGNING)?,
        })
    }

    fn raw_public_keys(&self) -> PublisherKeyPair<'_> {
        PublisherKeyPair::new(
            self.ed25519.public_key().as_ref(),
            self.ml_dsa_65.public_key().as_ref(),
        )
    }

    /// The key id of the publisher's public keys, built independently of
    /// `KeyId::compute`: the label, then each raw public key prefixed with its byte length as a
    /// big-endian `u64`, Ed25519 first, hashed with SHA-256, as lowercase hex.
    fn key_id(&self) -> String {
        let ed25519: &[u8] = self.ed25519.public_key().as_ref();
        let ml_dsa_65: &[u8] = self.ml_dsa_65.public_key().as_ref();
        let mut input = KEY_ID_LABEL.to_vec();
        for key in [ed25519, ml_dsa_65] {
            input.extend_from_slice(&u64::try_from(key.len()).unwrap_or(u64::MAX).to_be_bytes());
            input.extend_from_slice(key);
        }
        digest(&SHA256, &input)
            .as_ref()
            .iter()
            .flat_map(|byte| [byte >> 4, byte & 0x0f])
            .map(|nibble| char::from_digit(u32::from(nibble), 16).unwrap_or('?'))
            .collect()
    }

    fn ml_dsa_65_signature(&self, message: &[u8]) -> Result<Vec<u8>, Unspecified> {
        let mut signature = vec![0; ML_DSA_65_SIGNING.signature_len()];
        let length = self.ml_dsa_65.sign(message, &mut signature)?;
        signature.truncate(length);
        Ok(signature)
    }

    /// The pack envelope carrying `manifest_text`, with one Ed25519 and one ML-DSA-65 signature of
    /// this publisher over its pre-authentication encoding.
    pub fn signed_pack(&self, manifest_text: &str) -> Result<Vec<u8>, Unspecified> {
        let pae = pre_authentication_encoding(PACK_PAYLOAD_TYPE, manifest_text.as_bytes());
        let key_id = self.key_id();
        let envelope = json!({
            "payloadType": PACK_PAYLOAD_TYPE,
            "payload": STANDARD.encode(manifest_text),
            "signatures": [
                {
                    "alg": "ed25519",
                    "keyid": key_id,
                    "sig": STANDARD.encode(self.ed25519.sign(&pae)),
                },
                {
                    "alg": "ml-dsa-65",
                    "keyid": key_id,
                    "sig": STANDARD.encode(self.ml_dsa_65_signature(&pae)?),
                },
            ],
        });
        Ok(envelope.to_string().into_bytes())
    }

    /// Validates `envelope` with `validate_pack` against this publisher's raw public keys,
    /// threshold 1, with the `aws-lc-rs` adapters.
    pub fn validate(&self, envelope: &[u8]) -> Result<(), PackError> {
        let algorithms: [&dyn SignatureAlgorithm; 2] = [&AwsLcEd25519, &AwsLcMlDsa65];
        validate_pack(
            envelope,
            &[self.raw_public_keys()],
            1,
            &AwsLcSha256,
            &algorithms,
        )
    }
}
