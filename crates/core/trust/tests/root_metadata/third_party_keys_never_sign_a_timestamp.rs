// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Third-party keys never sign a timestamp" (R33): a timestamp signed with both
//! algorithms by every key of an imported third-party root is refused for the `timestamp` role by
//! the role scope policy of `TrustRoot::verify_for`.

// The scenario is a build with the third-party root switch.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::{Role, TrustError};

use crate::root_payload::signed_text_by;
use crate::third_party_root_payload::{
    ThirdPartyRoles, imported, imported_trust_roots, verify_for,
};

const TIMESTAMP_PAYLOAD_TYPE: &str = "application/vnd.nolishido.timestamp+json";
const TIMESTAMP: &str = "opaque timestamp bytes";

#[test]
fn timestamp_signed_by_third_party_keys_is_refused() {
    let roles = ThirdPartyRoles::third_party();
    let trust_roots =
        imported_trust_roots(&roles).expect("the third-party root is imported with its id");
    let third_party = imported(&trust_roots).expect("the imported root is listed as third-party");
    let timestamp = signed_text_by(
        &[&roles.root, &roles.publishers, &roles.registry],
        TIMESTAMP_PAYLOAD_TYPE,
        TIMESTAMP,
    );

    let result = verify_for(third_party, Role::Timestamp, &timestamp);

    assert!(
        matches!(result, Err(TrustError::RoleOutOfScope(Role::Timestamp))),
        "expected RoleOutOfScope(Timestamp), got {result:?}"
    );
}
