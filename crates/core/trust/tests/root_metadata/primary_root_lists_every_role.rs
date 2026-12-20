// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Primary root lists every role" (G4).

use nolishido_trust::{Role, TrustError, TrustRoots};

use crate::root_payload::{PrimaryRoles, ROOT_PAYLOAD_TYPE, verify};

#[test]
fn primary_root_missing_a_role_is_refused() {
    let roles = PrimaryRoles::primary();
    let without_licence =
        verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload_without(Role::Licence)))
            .expect("root metadata delegating every role but licence is correctly signed");

    let result = TrustRoots::new(without_licence);

    assert!(
        matches!(result, Err(TrustError::PrimaryRoleMissing(Role::Licence))),
        "expected PrimaryRoleMissing(Licence), got {result:?}"
    );
}

#[test]
fn primary_root_missing_the_timestamp_role_is_refused() {
    let roles = PrimaryRoles::primary();
    let without_timestamp =
        verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload_without(Role::Timestamp)))
            .expect("root metadata delegating every role but timestamp is correctly signed");

    let result = TrustRoots::new(without_timestamp);

    assert!(
        matches!(result, Err(TrustError::PrimaryRoleMissing(Role::Timestamp))),
        "expected PrimaryRoleMissing(Timestamp), got {result:?}"
    );
}
