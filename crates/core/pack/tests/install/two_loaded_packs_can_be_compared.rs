// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Two loaded packs can be compared": a loaded pack is the same as another only when both were
//! loaded from the same signed bytes. The publisher lists two keys, and one of them is enough.

use std::error::Error;

use nolishido_pack::VerifiedPack;
use nolishido_trust::AwsLcSha256;
use serde_json::{Value, json};

use crate::recorded_pack::{PackRecord, load, publisher_keys_listed_as, sample_record};
use crate::sample_pack::sample_manifest;
use crate::signed_envelope::{PACK_PAYLOAD_TYPE, signed_text_by};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_ONE};

const FIRST_KEY: u8 = 0xa1;
const SECOND_KEY: u8 = 0xa2;

/// The sample pack at `version` with `name`, signed by the key of seed `signer` alone and loaded with its own
/// record.
fn loaded_pack(version: u64, name: &str, signer: u8) -> Result<VerifiedPack, Box<dyn Error>> {
    let mut manifest = sample_manifest()?;
    manifest.insert("version".to_owned(), json!(version));
    manifest.insert("identity".to_owned(), json!({ "name": { "en": name } }));
    let envelope = signed_text_by(
        &SigningKeySet::new(&[signer], THRESHOLD_ONE),
        PACK_PAYLOAD_TYPE,
        &Value::Object(manifest).to_string(),
    );
    let record = PackRecord {
        version,
        ..sample_record(&envelope)?
    };
    let publisher = SigningKeySet::new(&[FIRST_KEY, SECOND_KEY], THRESHOLD_ONE);
    let keys = publisher_keys_listed_as(&publisher)?;
    Ok(load(&record, &envelope, &keys, &AwsLcSha256)?)
}

#[test]
fn same_pack_signed_again_and_in_another_version() {
    let first = loaded_pack(1, "Sample pack", FIRST_KEY).expect("version 1 loads");
    let others = [
        loaded_pack(1, "Sample pack", FIRST_KEY).expect("the same bytes load again"),
        loaded_pack(1, "Sample pack", SECOND_KEY)
            .expect("version 1 signed by the second key loads"),
        loaded_pack(2, "Sample pack", FIRST_KEY).expect("version 2 loads"),
        loaded_pack(1, "Another name", FIRST_KEY).expect("version 1 with another name loads"),
    ];

    let same = others.each_ref().map(|other| first.is_same_as(other));

    assert_eq!(same, [true, false, false, false]);
}
