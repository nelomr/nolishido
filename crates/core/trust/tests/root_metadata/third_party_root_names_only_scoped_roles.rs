// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Third-party root names only scoped roles" (G8): third-party root metadata that
//! names the `release`, `licence` or `timestamp` role, correctly signed, with its trust root id as fingerprint
//! and a registry location, is refused at import by the role scope policy, and the refused import
//! adds nothing.

// The scenarios are a build with the third-party root switch.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::{Role, TrustError};

use crate::root_payload::{RootRole, THRESHOLD_ONE};
use crate::third_party_root_payload::{
    ThirdPartyRoles, import, listed, primary_trust_roots, verified_id,
};

#[test]
fn third_party_root_naming_the_release_role_is_refused() {
    let roles = ThirdPartyRoles::third_party();
    let release = RootRole::new(&[0xe1], THRESHOLD_ONE);
    let envelope = roles.signed(roles.payload_naming("release", &release));
    let third_party_id =
        verified_id(&envelope).expect("the third-party root metadata is correctly signed");
    let (mut trust_roots, _) =
        primary_trust_roots().expect("the list of trust roots holds the primary root");
    let before = listed(&trust_roots);

    let result = import(&mut trust_roots, &envelope, &third_party_id);

    assert!(
        matches!(result, Err(TrustError::RoleOutOfScope(Role::Release))),
        "expected RoleOutOfScope(Release), got {result:?}"
    );
    assert_eq!(
        listed(&trust_roots),
        before,
        "a refused import adds nothing"
    );
}

#[test]
fn third_party_root_naming_the_licence_role_is_refused() {
    let roles = ThirdPartyRoles::third_party();
    let licence = RootRole::new(&[0xe2], THRESHOLD_ONE);
    let envelope = roles.signed(roles.payload_naming("licence", &licence));
    let third_party_id =
        verified_id(&envelope).expect("the third-party root metadata is correctly signed");
    let (mut trust_roots, _) =
        primary_trust_roots().expect("the list of trust roots holds the primary root");
    let before = listed(&trust_roots);

    let result = import(&mut trust_roots, &envelope, &third_party_id);

    assert!(
        matches!(result, Err(TrustError::RoleOutOfScope(Role::Licence))),
        "expected RoleOutOfScope(Licence), got {result:?}"
    );
    assert_eq!(
        listed(&trust_roots),
        before,
        "a refused import adds nothing"
    );
}

#[test]
fn third_party_root_naming_the_timestamp_role_is_refused() {
    let roles = ThirdPartyRoles::third_party();
    let timestamp = RootRole::new(&[0xe3], THRESHOLD_ONE);
    let envelope = roles.signed(roles.payload_naming("timestamp", &timestamp));
    let third_party_id =
        verified_id(&envelope).expect("the third-party root metadata is correctly signed");
    let (mut trust_roots, _) =
        primary_trust_roots().expect("the list of trust roots holds the primary root");
    let before = listed(&trust_roots);

    let result = import(&mut trust_roots, &envelope, &third_party_id);

    assert!(
        matches!(result, Err(TrustError::RoleOutOfScope(Role::Timestamp))),
        "expected RoleOutOfScope(Timestamp), got {result:?}"
    );
    assert_eq!(
        listed(&trust_roots),
        before,
        "a refused import adds nothing"
    );
}
