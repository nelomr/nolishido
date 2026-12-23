// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Loaded pack is the one recorded": a load compares the pack with the id, the version
//! and the SHA-256 recorded at its install. Every pack is correctly signed by the sample publisher,
//! and each record differs from its pack only in what its scenario names.

use nolishido_pack::{EntryField, PackError};
use nolishido_trust::{AwsLcSha256, Digest, DigestUnavailable, TrustError};
use serde_json::json;

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::recorded_pack::{PackRecord, listed_publisher_keys, load, sample_record};

/// A digest that cannot compute any SHA-256.
struct UnavailableDigest;

impl Digest for UnavailableDigest {
    fn sha256(&self, _data: &[u8]) -> Result<[u8; 32], DigestUnavailable> {
        Err(DigestUnavailable)
    }
}

#[test]
fn another_version_of_the_pack_is_refused_at_load() {
    let version_1 = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let version_2 = signed_sample_pack_with(|manifest| {
        manifest.insert("version".to_owned(), json!(2));
    })
    .expect("the sample manifest is a JSON object");
    let record = PackRecord {
        version: 2,
        ..sample_record(&version_2).expect("the SHA-256 of the envelope is available")
    };
    let keys = listed_publisher_keys().expect("the publishers list lists the publisher");

    let result = load(&record, &version_1, &keys, &AwsLcSha256);

    assert!(
        matches!(
            result,
            Err(PackError::EntryMismatch {
                field: EntryField::Sha256,
                ..
            })
        ),
        "expected EntryMismatch(Sha256), got {result:?}"
    );
}

#[test]
fn record_of_another_id_is_refused_at_load() {
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let record = PackRecord {
        id: "other-pack",
        ..sample_record(&envelope).expect("the SHA-256 of the envelope is available")
    };
    let keys = listed_publisher_keys().expect("the publishers list lists the publisher");

    let result = load(&record, &envelope, &keys, &AwsLcSha256);

    assert!(
        matches!(
            result,
            Err(PackError::EntryMismatch {
                field: EntryField::Id,
                ..
            })
        ),
        "expected EntryMismatch(Id), got {result:?}"
    );
}

#[test]
fn record_of_another_version_is_refused_at_load() {
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let record = PackRecord {
        version: 2,
        ..sample_record(&envelope).expect("the SHA-256 of the envelope is available")
    };
    let keys = listed_publisher_keys().expect("the publishers list lists the publisher");

    let result = load(&record, &envelope, &keys, &AwsLcSha256);

    assert!(
        matches!(
            result,
            Err(PackError::EntryMismatch {
                field: EntryField::Version,
                ..
            })
        ),
        "expected EntryMismatch(Version), got {result:?}"
    );
}

#[test]
fn damaged_envelope_is_refused_by_its_hash() {
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let record = sample_record(&envelope).expect("the SHA-256 of the envelope is available");
    let keys = listed_publisher_keys().expect("the publishers list lists the publisher");
    let cut_short = envelope
        .strip_suffix('}')
        .expect("the envelope is a JSON object");

    let result = load(&record, cut_short, &keys, &AwsLcSha256);

    assert!(
        matches!(
            result,
            Err(PackError::EntryMismatch {
                field: EntryField::Sha256,
                ..
            })
        ),
        "expected EntryMismatch(Sha256), got {result:?}"
    );
}

#[test]
fn unavailable_digest_refuses_the_pack_at_load() {
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let record = sample_record(&envelope).expect("the SHA-256 of the envelope is available");
    let keys = listed_publisher_keys().expect("the publishers list lists the publisher");

    let result = load(&record, &envelope, &keys, &UnavailableDigest);

    assert!(
        matches!(result, Err(PackError::Trust(TrustError::DigestUnavailable))),
        "expected Trust(DigestUnavailable), got {result:?}"
    );
}
