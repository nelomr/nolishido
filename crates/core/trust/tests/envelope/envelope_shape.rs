// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Envelope shape".

use nolishido_trust::{MalformedReason, TrustError};
use serde_json::json;

use crate::one_key_role::{PACK_PAYLOAD_TYPE, PAYLOAD, signed_envelope, verify};

#[test]
fn envelope_without_payload_type_is_refused() {
    let mut members = signed_envelope(PACK_PAYLOAD_TYPE, PAYLOAD);
    members.remove("payloadType");

    let result = verify(members);

    assert!(
        matches!(result, Err(TrustError::Malformed(MalformedReason::Shape))),
        "expected Malformed(Shape), got {result:?}"
    );
}

#[test]
fn envelope_with_a_payload_that_is_not_base64_is_refused() {
    let mut members = signed_envelope(PACK_PAYLOAD_TYPE, PAYLOAD);
    members.insert("payload".to_owned(), json!("%%not base64%%"));

    let result = verify(members);

    assert!(
        matches!(result, Err(TrustError::Malformed(MalformedReason::Base64))),
        "expected Malformed(Base64), got {result:?}"
    );
}
