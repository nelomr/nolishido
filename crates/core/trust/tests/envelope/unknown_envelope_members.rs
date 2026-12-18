// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Unknown envelope members refused".

use nolishido_trust::{MalformedReason, TrustError};
use serde_json::json;

use crate::one_key_role::{PACK_PAYLOAD_TYPE, PAYLOAD, signed_envelope, verify};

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
