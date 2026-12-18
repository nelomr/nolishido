// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Rotation of a listed trust root" (H-d), the third-party root scenarios: the list
//! of trust roots holds the primary root and the third-party root of the third-party roles
//! imported at version 1, and root metadata version 2 of the successor third-party roles, signed
//! by a threshold of the version 1 and version 2 `root` keys, is rotated in it by the third-party
//! root's trust root id. An accepted rotation replaces the listed root and keeps its id and kind;
//! a refused one leaves the list unchanged.

// The scenarios are a build with the third-party root switch.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::{Role, RootKind, TrustError, TrustRootId, TrustRoots, Version};
use serde_json::{Map, Value};

use crate::listed_trust_roots::{listed_versions, rotate_in_list};
use crate::root_payload::{ROOT_PAYLOAD_TYPE, RootRole, THRESHOLD_ONE, signed_by};
use crate::third_party_root_payload::{ThirdPartyRoles, imported, imported_trust_roots};

const VERSION_N_PLUS_1: u64 = 2;

/// The list of trust roots holding the primary root and the third-party root of `roles` imported
/// at version N, and the third-party root's trust root id; `None` when the import fails.
fn third_party_at_version_n(roles: &ThirdPartyRoles) -> Option<(TrustRoots, TrustRootId)> {
    let trust_roots = imported_trust_roots(roles).ok()?;
    let id = imported(&trust_roots)?.root().id().clone();
    Some((trust_roots, id))
}

/// An envelope of root metadata N+1 made of `payload`, signed by a threshold of the `root` keys
/// of `old` (version N) and of `new` (version N+1).
fn rotation(old: &ThirdPartyRoles, new: &ThirdPartyRoles, payload: Map<String, Value>) -> String {
    signed_by(&[&old.root, &new.root], ROOT_PAYLOAD_TYPE, payload)
}

#[test]
fn third_party_root_rotation_in_the_list_replaces_it_and_keeps_its_id() {
    let (old, new) = (ThirdPartyRoles::third_party(), ThirdPartyRoles::successor());
    let (mut trust_roots, third_party_id) =
        third_party_at_version_n(&old).expect("the third-party root is imported with its id");
    let before = listed_versions(&trust_roots);
    let envelope = rotation(&old, &new, new.payload_at(VERSION_N_PLUS_1));

    let result = rotate_in_list(&mut trust_roots, &third_party_id, &envelope);

    let next = Version::new(VERSION_N_PLUS_1);
    assert_eq!(
        result.ok(),
        Some((third_party_id.clone(), RootKind::ThirdParty, next)),
        "expected the rotated third-party root at version N+1 with the id of version N"
    );
    let primary = before
        .first()
        .cloned()
        .expect("the primary root is listed first");
    assert_eq!(
        listed_versions(&trust_roots),
        vec![primary, (third_party_id, RootKind::ThirdParty, next)],
        "expected the third-party root replaced and the primary root unchanged"
    );
    assert!(
        imported(&trust_roots).is_some_and(
            |listed| listed.root().role_keys(Role::Root) == Some(&new.root.role_keys())
        ),
        "expected the listed third-party root to hold the version N+1 root keys"
    );
}

#[test]
fn third_party_root_rotation_naming_the_release_role_is_refused() {
    let (old, new) = (ThirdPartyRoles::third_party(), ThirdPartyRoles::successor());
    let (mut trust_roots, third_party_id) =
        third_party_at_version_n(&old).expect("the third-party root is imported with its id");
    let before = listed_versions(&trust_roots);
    let release = RootRole::new(&[0xe1], THRESHOLD_ONE);
    let envelope = rotation(
        &old,
        &new,
        new.payload_naming_at(VERSION_N_PLUS_1, "release", &release),
    );

    let result = rotate_in_list(&mut trust_roots, &third_party_id, &envelope);

    assert!(
        matches!(result, Err(TrustError::RoleOutOfScope(Role::Release))),
        "expected RoleOutOfScope(Release), got {result:?}"
    );
    assert_eq!(
        listed_versions(&trust_roots),
        before,
        "the listed third-party root is still version N"
    );
}

#[test]
fn third_party_root_rotation_without_a_registry_location_is_refused() {
    let (old, new) = (ThirdPartyRoles::third_party(), ThirdPartyRoles::successor());
    let (mut trust_roots, third_party_id) =
        third_party_at_version_n(&old).expect("the third-party root is imported with its id");
    let before = listed_versions(&trust_roots);
    let envelope = rotation(
        &old,
        &new,
        new.payload_without_registry_url_at(VERSION_N_PLUS_1),
    );

    let result = rotate_in_list(&mut trust_roots, &third_party_id, &envelope);

    assert!(
        matches!(result, Err(TrustError::RegistryUrlMissing)),
        "expected RegistryUrlMissing, got {result:?}"
    );
    assert_eq!(
        listed_versions(&trust_roots),
        before,
        "the listed third-party root is still version N"
    );
}
