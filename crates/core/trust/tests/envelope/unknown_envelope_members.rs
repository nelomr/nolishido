// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Unknown envelope members refused".

use nolishido_trust::{MalformedReason, TrustError};
use serde_json::{Value, json};

use crate::one_key_role::{PACK_PAYLOAD_TYPE, PAYLOAD, signed_envelope, verify, verify_value};

#[test]
fn envelope_with_an_unknown_member_is_refused() {
    let mut members = signed_envelope(PACK_PAYLOAD_TYPE, PAYLOAD);
    members.insert("comment".to_owned(), json!("not defined by the format"));

    let result = verify(members);

    assert!(
        matches!(result, Err(TrustError::Malformed(MalformedReason::Shape))),
        "expected Malformed(Shape), got {result:?}"
    );
}

/// A signature entry given as a JSON array of its members in format order.
fn signature_entry_as_array(entry: &Value) -> Value {
    json!([entry["alg"], entry["keyid"], entry["sig"]])
}

#[test]
fn envelope_given_as_a_non_object_json_value_is_refused() {
    let members = signed_envelope(PACK_PAYLOAD_TYPE, PAYLOAD);
    let whole_envelope_as_array = json!([
        members["payloadType"],
        members["payload"],
        members["signatures"],
    ]);
    let entries: Vec<Value> = members["signatures"]
        .as_array()
        .into_iter()
        .flatten()
        .map(signature_entry_as_array)
        .collect();
    let mut entries_as_arrays = members;
    entries_as_arrays.insert("signatures".to_owned(), Value::Array(entries));

    let not_refused: Vec<_> = [
        ("envelope as an array", whole_envelope_as_array),
        (
            "signature entries as arrays",
            Value::Object(entries_as_arrays),
        ),
    ]
    .into_iter()
    .map(|(level, envelope)| (level, verify_value(&envelope)))
    .filter(|(_, result)| !matches!(result, Err(TrustError::Malformed(MalformedReason::Shape))))
    .collect();

    assert!(
        not_refused.is_empty(),
        "expected Malformed(Shape) at every level, got {not_refused:?}"
    );
}
