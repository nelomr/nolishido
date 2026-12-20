// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Root metadata lists roles".

use nolishido_trust::{Role, TrustError};

use crate::root_payload::{
    PUBLISHERS_LIST_PAYLOAD_TYPE, PrimaryRoles, ROOT_PAYLOAD_TYPE, RootRole, THRESHOLD_TWO, verify,
};

#[test]
fn root_metadata_signed_by_its_root_keys_is_trusted() {
    let roles = PrimaryRoles::primary();

    let result = verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload()));

    let verified = result.expect("root metadata signed by a threshold of its root keys is trusted");
    for (name, role, listed) in roles.listed() {
        assert!(
            verified.role_keys(role) == Some(&listed.role_keys()),
            "expected the listed keys and threshold of the {name} role"
        );
    }
}

#[test]
fn root_metadata_listing_the_timestamp_role_is_read() {
    // The primary roles delegate `timestamp` one key with threshold 1.
    let roles = PrimaryRoles::primary();

    let result = verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload()));

    let verified = result.expect("root metadata signed by a threshold of its root keys is trusted");
    assert!(
        verified.role_keys(Role::Timestamp) == Some(&roles.timestamp.role_keys()),
        "expected the listed key and threshold of the timestamp role"
    );
}

#[test]
fn role_with_fewer_keys_than_its_threshold_is_refused() {
    let mut roles = PrimaryRoles::primary();
    // One key id listed twice: two keys, one distinct key id, threshold 2.
    roles.publishers = RootRole::new(&[0x21, 0x21], THRESHOLD_TWO);

    let result = verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload()));

    assert!(
        matches!(result, Err(TrustError::RoleThresholdUnreachable)),
        "expected RoleThresholdUnreachable, got {result:?}"
    );
}

#[test]
fn root_metadata_with_another_payload_type_is_refused() {
    let roles = PrimaryRoles::primary();

    let result = verify(&roles.signed_by_root(PUBLISHERS_LIST_PAYLOAD_TYPE, roles.payload()));

    assert!(
        matches!(result, Err(TrustError::WrongPayloadType)),
        "expected WrongPayloadType, got {result:?}"
    );
}
