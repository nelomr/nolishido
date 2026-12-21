// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Changed envelope never verifies as another document": a small envelope, correctly
//! signed by the one key of its role with both fake algorithms, is verified after every edit of one
//! byte: each byte replaced by each other value, each byte removed, and each value inserted at each
//! position. The keys are 32 bytes because the fake signature repeats the key, and the number of
//! edits grows with the length of the envelope.

use std::num::NonZeroU32;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::{KeyId, RoleKey, RoleKeys, SignatureAlgorithm, verify_envelope};
use serde_json::{Value, json};

use crate::dsse_pae::dsse_v1_pae;
use crate::fake_signature_algorithm::FakeSignatureAlgorithm;
use crate::one_key_role::{PACK_PAYLOAD_TYPE, PAYLOAD};

const ED25519_PUBLIC_KEY: [u8; 32] = [0x5a; 32];
const ML_DSA_65_PUBLIC_KEY: [u8; 32] = [0xa5; 32];

/// One change of one byte of an envelope.
#[derive(Debug, Clone, Copy)]
enum Edit {
    Replaced { at: usize, by: u8 },
    Removed { at: usize },
    Inserted { at: usize, byte: u8 },
}

impl Edit {
    /// The bytes of `envelope` after this edit.
    fn applied_to(self, envelope: &[u8]) -> Vec<u8> {
        let mut edited = envelope.to_vec();
        match self {
            Self::Replaced { at, by } => edited[at] = by,
            Self::Removed { at } => {
                edited.remove(at);
            }
            Self::Inserted { at, byte } => edited.insert(at, byte),
        }
        edited
    }
}

/// Every byte of `envelope` replaced by each of the 255 other values.
fn replacements(envelope: &[u8]) -> impl Iterator<Item = Edit> {
    envelope.iter().enumerate().flat_map(|(at, &original)| {
        (0..=u8::MAX)
            .filter(move |&by| by != original)
            .map(move |by| Edit::Replaced { at, by })
    })
}

/// Every byte of `envelope` removed.
fn removals(envelope: &[u8]) -> impl Iterator<Item = Edit> {
    (0..envelope.len()).map(|at| Edit::Removed { at })
}

/// Each of the 256 values inserted before every byte of `envelope` and after the last one.
fn insertions(envelope: &[u8]) -> impl Iterator<Item = Edit> {
    (0..=envelope.len()).flat_map(|at| (0..=u8::MAX).map(move |byte| Edit::Inserted { at, byte }))
}

fn key_id() -> String {
    "ab".repeat(32)
}

/// The role whose only key signs the envelope, with threshold 1.
fn role() -> RoleKeys {
    let key = RoleKey::new(
        KeyId::new(key_id()),
        ED25519_PUBLIC_KEY.to_vec(),
        ML_DSA_65_PUBLIC_KEY.to_vec(),
    );
    RoleKeys::new(vec![key], NonZeroU32::MIN)
}

fn signature_entry(algorithm: &FakeSignatureAlgorithm, public_key: &[u8]) -> Value {
    let pae = dsse_v1_pae(PACK_PAYLOAD_TYPE, PAYLOAD);
    json!({
        "alg": algorithm.wire_id(),
        "keyid": key_id(),
        "sig": STANDARD.encode(algorithm.sign(public_key, &pae)),
    })
}

/// The envelope of the pack payload, correctly signed by the key of the role.
fn signed_envelope() -> Vec<u8> {
    json!({
        "payloadType": PACK_PAYLOAD_TYPE,
        "payload": STANDARD.encode(PAYLOAD),
        "signatures": [
            signature_entry(&FakeSignatureAlgorithm::ed25519(), &ED25519_PUBLIC_KEY),
            signature_entry(&FakeSignatureAlgorithm::ml_dsa_65(), &ML_DSA_65_PUBLIC_KEY),
        ],
    })
    .to_string()
    .into_bytes()
}

/// Whether verifying `envelope` against `role` refuses it or returns exactly the signed payload
/// type and payload.
fn refused_or_unchanged(envelope: &[u8], role: &RoleKeys) -> bool {
    let ed25519 = FakeSignatureAlgorithm::ed25519();
    let ml_dsa_65 = FakeSignatureAlgorithm::ml_dsa_65();
    let algorithms: [&dyn SignatureAlgorithm; 2] = [&ed25519, &ml_dsa_65];
    verify_envelope(envelope, role, &algorithms).map_or(true, |verified| {
        verified.payload_type() == PACK_PAYLOAD_TYPE && verified.payload() == PAYLOAD
    })
}

#[test]
fn envelope_with_one_byte_changed_is_refused_or_keeps_its_content() {
    let envelope = signed_envelope();
    let role = role();

    let found = replacements(&envelope)
        .chain(removals(&envelope))
        .chain(insertions(&envelope))
        .find(|edit| !refused_or_unchanged(&edit.applied_to(&envelope), &role));

    assert!(
        found.is_none(),
        "an edited envelope verified as another document: {found:?}"
    );
}
