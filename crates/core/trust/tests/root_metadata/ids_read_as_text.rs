// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Pack and key ids read as text".

use nolishido_trust::{AwsLcSha256, KeyId, PackId};

use crate::computed_key_id::computed_key_id;

#[test]
fn key_id_reads_as_the_text_of_its_keys() {
    let ed25519 = [0x11; 32];
    let ml_dsa_65 = [0x22; 1952];
    let expected = computed_key_id(&ed25519, &ml_dsa_65);

    let key_id = KeyId::compute(&ed25519, &ml_dsa_65, &AwsLcSha256).unwrap();
    let text = key_id.as_str();

    assert_eq!(text, expected);
    assert_eq!(text.len(), 64);
    assert!(
        text.bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
        "not lowercase hex: {text}"
    );
}

#[test]
fn pack_id_reads_as_its_own_text() {
    let pack_id = PackId::new("library".to_owned());

    assert_eq!(pack_id.as_str(), "library");
}
