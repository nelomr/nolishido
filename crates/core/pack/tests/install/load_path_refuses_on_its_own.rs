// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Load path refuses on its own": loading an installed pack through
//! `verify_pack`, with only its record, the sample publisher's keys and no registry or publishers
//! metadata, applies the payload type, manifest format and total size checks that `install` masks
//! behind earlier stages (the publisher peek, its `JsonObject` probe and install step 1). Requirement
//! "Catalog of a loaded pack": a pack that loads gives the catalog that was checked with it.

use nolishido_pack::{Oversize, PackError, QuestionType};
use nolishido_trust::{AwsLcSha256, MalformedReason, TrustError};
use serde_json::Value;

use crate::publishers_list_payload::sample_publisher_keys;
use crate::recorded_pack::{listed_publisher_keys, load, sample_record};
use crate::sample_pack::{sample_manifest, signed_pack};
use crate::signed_envelope::{REGISTRY_INDEX_PAYLOAD_TYPE, signed_text_by};
use crate::sized_pack::signed_pack_of_length;

/// 25 MiB: the pack total limit.
const PACK_LIMIT: usize = 26_214_400;

/// The members of the version-1 manifest in the order the strict format declares them, which is
/// the order a serde-derived struct reads the elements of a JSON sequence in.
const MANIFEST_MEMBER_ORDER: [&str; 15] = [
    "format_version",
    "id",
    "publisher",
    "version",
    "identity",
    "catalog",
    "api",
    "disclaimer",
    "theme",
    "companion",
    "blocks",
    "entity_kinds",
    "onboarding",
    "required_modules",
    "assets",
];

#[test]
fn installed_pack_of_another_payload_type_is_refused_at_load() {
    // GIVEN a publisher-signed envelope whose payload type is not the pack payload type (its
    // payload is the valid sample manifest).
    let manifest = sample_manifest().expect("the sample manifest is a JSON object");
    let envelope = signed_text_by(
        &sample_publisher_keys(),
        REGISTRY_INDEX_PAYLOAD_TYPE,
        &Value::Object(manifest).to_string(),
    );

    // WHEN it is loaded.
    let publisher_keys =
        listed_publisher_keys().expect("the valid chain's publishers list lists the publisher");
    let record = sample_record(&envelope).expect("the SHA-256 of the envelope is available");
    let result = load(&record, &envelope, &publisher_keys, &AwsLcSha256);

    // THEN it is refused as a wrong payload type.
    assert!(
        matches!(result, Err(PackError::Trust(TrustError::WrongPayloadType))),
        "expected Trust(WrongPayloadType), got {result:?}"
    );
}

#[test]
fn installed_pack_whose_manifest_is_a_json_array_is_refused_at_load() {
    // GIVEN a publisher-signed pack envelope whose payload is a JSON array: the sample manifest's
    // values in the order the strict format declares its members. A serde-derived struct also
    // accepts a JSON sequence, mapping its elements to the fields by position, so this array
    // carries a complete manifest and only the `JsonObject` wrapper refuses it.
    let manifest = sample_manifest().expect("the sample manifest is a JSON object");
    let values: Vec<Value> = MANIFEST_MEMBER_ORDER
        .iter()
        .map(|member| manifest.get(*member).cloned().unwrap_or(Value::Null))
        .collect();
    let envelope = signed_pack(&Value::Array(values).to_string());

    // WHEN it is loaded.
    let publisher_keys =
        listed_publisher_keys().expect("the valid chain's publishers list lists the publisher");
    let record = sample_record(&envelope).expect("the SHA-256 of the envelope is available");
    let result = load(&record, &envelope, &publisher_keys, &AwsLcSha256);

    // THEN it is refused as malformed.
    assert!(
        matches!(
            result,
            Err(PackError::Malformed {
                reason: MalformedReason::Shape,
                ..
            })
        ),
        "expected Malformed(Shape), got {result:?}"
    );
}

#[test]
fn oversized_installed_pack_is_refused_at_load() {
    // GIVEN an envelope over 26_214_400 bytes (the signed sample pack, its assets within their
    // limit, padded to one byte over).
    let envelope =
        signed_pack_of_length(PACK_LIMIT + 1).expect("the sample manifest is a JSON object");
    assert_eq!(
        envelope.len(),
        PACK_LIMIT + 1,
        "the envelope is 25 MiB plus one byte"
    );

    // WHEN it is loaded.
    let publisher_keys =
        listed_publisher_keys().expect("the valid chain's publishers list lists the publisher");
    let record = sample_record(&envelope).expect("the SHA-256 of the envelope is available");
    let result = load(&record, &envelope, &publisher_keys, &AwsLcSha256);

    // THEN it is refused as oversized before any parse.
    assert!(
        matches!(
            result,
            Err(PackError::Oversized {
                limit: Oversize::Pack,
                ..
            })
        ),
        "expected Oversized(Pack), got {result:?}"
    );
}

#[test]
fn loaded_pack_gives_its_catalog() {
    let manifest = sample_manifest().expect("the sample manifest is a JSON object");
    let envelope = signed_pack(&Value::Object(manifest).to_string());
    let publisher_keys =
        listed_publisher_keys().expect("the valid chain's publishers list lists the publisher");
    let record = sample_record(&envelope).expect("the SHA-256 of the envelope is available");

    let loaded =
        load(&record, &envelope, &publisher_keys, &AwsLcSha256).expect("the sample pack loads");

    let types: Vec<_> = loaded
        .catalog()
        .question_types()
        .map(QuestionType::id)
        .collect();
    assert_eq!(
        types,
        [
            "branch-loans",
            "branch-events",
            "copy-status",
            "room-booking"
        ]
    );
}
