// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Root import with out-of-band fingerprint", the "scoped to `publishers` and
//! `registry`" half of "Matching fingerprint adds the root" (the listing half is asserted by
//! another scenario): the imported third-party root verifies envelopes for its `publishers` and
//! `registry` roles with their reserved payload types, and is out of scope for `release` and
//! `licence` through `TrustRoot::verify_for`.

// The scenario is a build with the third-party root switch.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::{Role, TrustError, VerifiedEnvelope};

use crate::root_payload::{PUBLISHERS_LIST_PAYLOAD_TYPE, signed_text_by};
use crate::third_party_root_payload::{
    ThirdPartyRoles, imported, imported_trust_roots, verify_for,
};

const REGISTRY_INDEX_PAYLOAD_TYPE: &str = "application/vnd.nolishido.registry-index+json";
const RELEASE_MANIFEST_PAYLOAD_TYPE: &str = "application/vnd.nolishido.release-manifest+json";
const LICENCE_TOKEN_PAYLOAD_TYPE: &str = "application/vnd.nolishido.licence+json";

const PUBLISHERS_LIST: &str = "opaque publishers list bytes";
const REGISTRY_INDEX: &str = "opaque registry index bytes";
const RELEASE_MANIFEST: &str = "opaque release manifest bytes";
const LICENCE_TOKEN: &str = "opaque licence token bytes";

/// Whether `result` accepted an envelope of exactly `payload_type` carrying exactly `payload`.
fn accepted_as(
    result: &Result<VerifiedEnvelope, TrustError>,
    payload_type: &str,
    payload: &str,
) -> bool {
    matches!(
        result,
        Ok(verified)
            if verified.payload_type() == payload_type && verified.payload() == payload.as_bytes()
    )
}

#[test]
fn matching_fingerprint_adds_the_root_scoped_to_publishers_and_registry() {
    let roles = ThirdPartyRoles::third_party();
    let trust_roots =
        imported_trust_roots(&roles).expect("the third-party root is imported with its id");
    let third_party = imported(&trust_roots).expect("the imported root is listed as third-party");
    let every_key = [&roles.root, &roles.publishers, &roles.registry];
    let publishers_list = signed_text_by(
        &[&roles.publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        PUBLISHERS_LIST,
    );
    let registry_index = signed_text_by(
        &[&roles.registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        REGISTRY_INDEX,
    );
    let release_manifest =
        signed_text_by(&every_key, RELEASE_MANIFEST_PAYLOAD_TYPE, RELEASE_MANIFEST);
    let licence_token = signed_text_by(&every_key, LICENCE_TOKEN_PAYLOAD_TYPE, LICENCE_TOKEN);

    let publishers = verify_for(third_party, Role::Publishers, &publishers_list);
    let registry = verify_for(third_party, Role::Registry, &registry_index);
    let release = verify_for(third_party, Role::Release, &release_manifest);
    let licence = verify_for(third_party, Role::Licence, &licence_token);

    assert!(
        accepted_as(&publishers, PUBLISHERS_LIST_PAYLOAD_TYPE, PUBLISHERS_LIST),
        "expected the publishers list accepted as signed, got {publishers:?}"
    );
    assert!(
        accepted_as(&registry, REGISTRY_INDEX_PAYLOAD_TYPE, REGISTRY_INDEX),
        "expected the registry index accepted as signed, got {registry:?}"
    );
    assert!(
        matches!(release, Err(TrustError::RoleOutOfScope(Role::Release))),
        "expected RoleOutOfScope(Release), got {release:?}"
    );
    assert!(
        matches!(licence, Err(TrustError::RoleOutOfScope(Role::Licence))),
        "expected RoleOutOfScope(Licence), got {licence:?}"
    );
}
