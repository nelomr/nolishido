// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Signatures cover type and payload". Each test also checks its GIVEN: the
//! unaltered envelope is accepted, so a verifier that refuses everything fails.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_trust::TrustError;
use serde_json::json;

use crate::one_key_role::{PACK_PAYLOAD_TYPE, PAYLOAD, ROOT_PAYLOAD_TYPE, signed_envelope, verify};

#[test]
fn altered_payload_is_refused() {
    let mut members = signed_envelope(PACK_PAYLOAD_TYPE, PAYLOAD);
    let mut altered = PAYLOAD.to_vec();
    altered[0] ^= 0x01;
    members.insert("payload".to_owned(), json!(STANDARD.encode(&altered)));

    let result = verify(members);

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
    let verified = verify(signed_envelope(PACK_PAYLOAD_TYPE, PAYLOAD))
        .expect("the unaltered, correctly signed envelope is accepted");
    assert_eq!(verified.payload_type(), PACK_PAYLOAD_TYPE);
    assert_eq!(verified.payload(), PAYLOAD);
}

#[test]
fn altered_payload_type_is_refused() {
    let mut members = signed_envelope(PACK_PAYLOAD_TYPE, PAYLOAD);
    members.insert("payloadType".to_owned(), json!(ROOT_PAYLOAD_TYPE));

    let result = verify(members);

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
    let verified = verify(signed_envelope(PACK_PAYLOAD_TYPE, PAYLOAD))
        .expect("the unaltered, correctly signed envelope is accepted");
    assert_eq!(verified.payload_type(), PACK_PAYLOAD_TYPE);
    assert_eq!(verified.payload(), PAYLOAD);
}
