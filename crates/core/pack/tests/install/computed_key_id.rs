// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Key ids of the fixtures, built per design.md "Key id" independently of `KeyId::compute`: the
//! label, then each raw public key prefixed with its byte length as a big-endian `u64`, Ed25519
//! first, hashed with the real `AwsLcSha256`.

use crate::sha256_hex::sha256_hex;

const KEY_ID_LABEL: &[u8] = b"nolishido-key-id-v1";

/// The key id of (`ed25519`, `ml_dsa_65`), as lowercase hex.
pub fn computed_key_id(ed25519: &[u8], ml_dsa_65: &[u8]) -> String {
    sha256_hex(&key_id_input(ed25519, ml_dsa_65))
}

fn key_id_input(ed25519: &[u8], ml_dsa_65: &[u8]) -> Vec<u8> {
    [
        KEY_ID_LABEL,
        &length_prefix(ed25519),
        ed25519,
        &length_prefix(ml_dsa_65),
        ml_dsa_65,
    ]
    .concat()
}

fn length_prefix(key: &[u8]) -> [u8; 8] {
    u64::try_from(key.len()).unwrap_or(u64::MAX).to_be_bytes()
}
