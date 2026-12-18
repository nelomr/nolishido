// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Third-party keys never sign a release manifest" (G8, G14): a release manifest
//! signed with both algorithms by every key of an imported third-party root is refused for the
//! `release` role by the role scope policy of `TrustRoot::verify_for`.

// The scenario is a build with the third-party root switch.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::{Role, TrustError};

use crate::root_payload::signed_text_by;
use crate::third_party_root_payload::{
    ThirdPartyRoles, imported, imported_trust_roots, verify_for,
};

const RELEASE_MANIFEST_PAYLOAD_TYPE: &str = "application/vnd.nolishido.release-manifest+json";
const RELEASE_MANIFEST: &str = "opaque release manifest bytes";

#[test]
fn release_manifest_signed_by_third_party_keys_is_refused() {
    let roles = ThirdPartyRoles::third_party();
    let trust_roots =
        imported_trust_roots(&roles).expect("the third-party root is imported with its id");
    let third_party = imported(&trust_roots).expect("the imported root is listed as third-party");
    let release_manifest = signed_text_by(
        &[&roles.root, &roles.publishers, &roles.registry],
        RELEASE_MANIFEST_PAYLOAD_TYPE,
        RELEASE_MANIFEST,
    );

    let result = verify_for(third_party, Role::Release, &release_manifest);

    assert!(
        matches!(result, Err(TrustError::RoleOutOfScope(Role::Release))),
        "expected RoleOutOfScope(Release), got {result:?}"
    );
}
