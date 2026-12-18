// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Root rotation N to N+1": a trusted root metadata version 3 of the primary roles
//! rotates to root metadata of the successor roles, whose `root` keys share none with version 3.

use nolishido_trust::{TrustError, VerifiedRoot, Version};

use crate::root_payload::{PrimaryRoles, ROOT_PAYLOAD_TYPE, rotate, signed_by, verify};

const TRUSTED_VERSION: u64 = 3;
const NEXT_VERSION: u64 = 4;
const SKIPPED_VERSION: u64 = 5;

/// Root metadata version 3 of `roles`, verified against its own `root` keys.
fn trusted_version_3(roles: &PrimaryRoles) -> Result<VerifiedRoot, TrustError> {
    verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload_at(TRUSTED_VERSION)))
}

#[test]
fn rotation_signed_by_both_key_sets_is_accepted() {
    let (old, new) = (PrimaryRoles::primary(), PrimaryRoles::successor());
    let trusted = trusted_version_3(&old).expect("root metadata version 3 is trusted");
    let envelope = signed_by(
        &[&old.root, &new.root],
        ROOT_PAYLOAD_TYPE,
        new.payload_at(NEXT_VERSION),
    );

    let result = rotate(&trusted, &envelope);

    let rotated = result.expect("a rotation signed by both key sets is accepted");
    assert_eq!(rotated.version(), Version::new(NEXT_VERSION));
    for (name, role, listed) in new.listed() {
        assert!(
            rotated.role_keys(role) == Some(&listed.role_keys()),
            "expected the version 4 keys and threshold of the {name} role"
        );
    }
}

#[test]
fn rotation_signed_only_by_the_old_root_is_refused() {
    let (old, new) = (PrimaryRoles::primary(), PrimaryRoles::successor());
    let trusted = trusted_version_3(&old).expect("root metadata version 3 is trusted");
    let envelope = signed_by(
        &[&old.root],
        ROOT_PAYLOAD_TYPE,
        new.payload_at(NEXT_VERSION),
    );

    let result = rotate(&trusted, &envelope);

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
}

#[test]
fn rotation_signed_only_by_the_new_root_is_refused() {
    let (old, new) = (PrimaryRoles::primary(), PrimaryRoles::successor());
    let trusted = trusted_version_3(&old).expect("root metadata version 3 is trusted");
    let envelope = signed_by(
        &[&new.root],
        ROOT_PAYLOAD_TYPE,
        new.payload_at(NEXT_VERSION),
    );

    let result = rotate(&trusted, &envelope);

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
}

#[test]
fn rotation_that_skips_a_version_is_refused() {
    let (old, new) = (PrimaryRoles::primary(), PrimaryRoles::successor());
    let trusted = trusted_version_3(&old).expect("root metadata version 3 is trusted");
    let envelope = signed_by(
        &[&old.root, &new.root],
        ROOT_PAYLOAD_TYPE,
        new.payload_at(SKIPPED_VERSION),
    );

    let result = rotate(&trusted, &envelope);

    assert!(
        matches!(result, Err(TrustError::RootVersionNotNext)),
        "expected RootVersionNotNext, got {result:?}"
    );
}
