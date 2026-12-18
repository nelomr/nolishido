// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Rotation of a listed trust root" (H-d), the primary root and unlisted id
//! scenarios: the list of trust roots holds the primary root of the primary roles at version 1,
//! and root metadata version 2 of the successor roles, signed by a threshold of the version 1 and
//! version 2 `root` keys, is rotated in it by trust root id. An accepted rotation replaces the
//! listed root and keeps its id and kind; a refused one leaves the list unchanged.

use nolishido_trust::{Role, RootKind, TrustError, TrustRoots, Version};
use serde_json::{Map, Value, json};

use crate::listed_trust_roots::{listed_versions, rotate_in_list};
use crate::root_payload::{PrimaryRoles, ROOT_PAYLOAD_TYPE, signed_by, verify};

const VERSION_N: u64 = 1;
const VERSION_N_PLUS_1: u64 = 2;

/// The list of trust roots whose primary root is the root metadata version N of `roles`.
fn primary_at_version_n(roles: &PrimaryRoles) -> Result<TrustRoots, TrustError> {
    TrustRoots::new(verify(
        &roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload_at(VERSION_N)),
    )?)
}

/// An envelope of root metadata N+1 made of `payload`, signed by a threshold of the `root` keys
/// of `old` (version N) and of `new` (version N+1).
fn rotation(old: &PrimaryRoles, new: &PrimaryRoles, payload: Map<String, Value>) -> String {
    signed_by(&[&old.root, &new.root], ROOT_PAYLOAD_TYPE, payload)
}

#[test]
fn primary_root_rotation_in_the_list_replaces_it_and_keeps_its_id() {
    let (old, new) = (PrimaryRoles::primary(), PrimaryRoles::successor());
    let mut trust_roots =
        primary_at_version_n(&old).expect("the list of trust roots holds the primary root");
    let primary_id = trust_roots.primary().root().id().clone();
    let envelope = rotation(&old, &new, new.payload_at(VERSION_N_PLUS_1));

    let result = rotate_in_list(&mut trust_roots, &primary_id, &envelope);

    let next = Version::new(VERSION_N_PLUS_1);
    assert_eq!(
        result.ok(),
        Some((primary_id.clone(), RootKind::Primary, next)),
        "expected the rotated primary root at version N+1 with the id of version N"
    );
    assert_eq!(
        listed_versions(&trust_roots),
        vec![(primary_id, RootKind::Primary, next)]
    );
    assert!(
        trust_roots.primary().root().role_keys(Role::Root) == Some(&new.root.role_keys()),
        "expected the listed primary root to hold the version N+1 root keys"
    );
}

#[test]
fn primary_root_rotation_missing_a_role_is_refused() {
    let (old, new) = (PrimaryRoles::primary(), PrimaryRoles::successor());
    let mut trust_roots =
        primary_at_version_n(&old).expect("the list of trust roots holds the primary root");
    let primary_id = trust_roots.primary().root().id().clone();
    let before = listed_versions(&trust_roots);
    let envelope = rotation(
        &old,
        &new,
        new.payload_without_at(VERSION_N_PLUS_1, Role::Licence),
    );

    let result = rotate_in_list(&mut trust_roots, &primary_id, &envelope);

    assert!(
        matches!(result, Err(TrustError::PrimaryRoleMissing(Role::Licence))),
        "expected PrimaryRoleMissing(Licence), got {result:?}"
    );
    assert_eq!(
        listed_versions(&trust_roots),
        before,
        "the listed primary root is still version N"
    );
}

#[test]
fn primary_root_rotation_with_a_registry_location_is_refused() {
    let (old, new) = (PrimaryRoles::primary(), PrimaryRoles::successor());
    let mut trust_roots =
        primary_at_version_n(&old).expect("the list of trust roots holds the primary root");
    let primary_id = trust_roots.primary().root().id().clone();
    let before = listed_versions(&trust_roots);
    let mut payload = new.payload_at(VERSION_N_PLUS_1);
    payload.insert(
        "registry_url".to_owned(),
        json!("https://registry.example.org/"),
    );
    let envelope = rotation(&old, &new, payload);

    let result = rotate_in_list(&mut trust_roots, &primary_id, &envelope);

    assert!(
        matches!(result, Err(TrustError::PrimaryRegistryUrl)),
        "expected PrimaryRegistryUrl, got {result:?}"
    );
    assert_eq!(
        listed_versions(&trust_roots),
        before,
        "the listed primary root is still version N"
    );
}

#[test]
fn rotation_of_an_unlisted_trust_root_id_is_refused() {
    let (old, new) = (PrimaryRoles::primary(), PrimaryRoles::successor());
    let mut trust_roots =
        primary_at_version_n(&old).expect("the list of trust roots holds the primary root");
    let unlisted_id = verify(&new.signed_by_root(ROOT_PAYLOAD_TYPE, new.payload()))
        .expect("the successor root metadata is correctly signed")
        .id()
        .clone();
    let before = listed_versions(&trust_roots);
    assert!(
        before.iter().all(|(id, _, _)| *id != unlisted_id),
        "the trust root id is not listed"
    );
    let envelope = rotation(&old, &new, new.payload_at(VERSION_N_PLUS_1));

    let result = rotate_in_list(&mut trust_roots, &unlisted_id, &envelope);

    assert!(
        matches!(result, Err(TrustError::TrustRootNotListed)),
        "expected TrustRootNotListed, got {result:?}"
    );
    assert_eq!(
        listed_versions(&trust_roots),
        before,
        "the list is unchanged"
    );
}
