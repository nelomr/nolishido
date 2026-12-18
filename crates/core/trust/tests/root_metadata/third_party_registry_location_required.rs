// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Third-party registry over HTTPS only" (G7, G16): a third-party root must carry its
//! registry location; imported without one it is refused, and the refused import adds nothing.

// The scenario is a build with the third-party root switch.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::TrustError;

use crate::third_party_root_payload::{
    ThirdPartyRoles, import, listed, primary_trust_roots, verified_id,
};

#[test]
fn third_party_root_without_a_registry_location_is_refused() {
    let roles = ThirdPartyRoles::third_party();
    let envelope = roles.signed(roles.payload_without_registry_url());
    let third_party_id =
        verified_id(&envelope).expect("the third-party root metadata is correctly signed");
    let (mut trust_roots, _) =
        primary_trust_roots().expect("the list of trust roots holds the primary root");
    let before = listed(&trust_roots);

    let result = import(&mut trust_roots, &envelope, &third_party_id);

    assert!(
        matches!(result, Err(TrustError::RegistryUrlMissing)),
        "expected RegistryUrlMissing, got {result:?}"
    );
    assert_eq!(
        listed(&trust_roots),
        before,
        "a refused import adds nothing"
    );
}
