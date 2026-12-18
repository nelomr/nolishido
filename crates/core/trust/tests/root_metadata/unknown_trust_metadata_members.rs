// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Unknown members refused in trust metadata", its root metadata scenario.

use nolishido_trust::{MalformedReason, TrustError};
use serde_json::json;

use crate::root_payload::{PrimaryRoles, ROOT_PAYLOAD_TYPE, verify};

#[test]
fn root_metadata_with_an_unknown_member_is_refused() {
    let roles = PrimaryRoles::primary();
    let mut payload = roles.payload();
    payload.insert("comment".to_owned(), json!("not defined by the format"));

    let result = verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, payload));

    assert!(
        matches!(result, Err(TrustError::Malformed(MalformedReason::Shape))),
        "expected Malformed(Shape), got {result:?}"
    );
}
