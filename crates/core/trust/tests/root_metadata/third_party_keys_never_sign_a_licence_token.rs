// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Third-party keys never sign a licence token" (G8, G14): a licence token signed
//! with both algorithms by every key of an imported third-party root is refused for the `licence`
//! role by the role scope policy of `TrustRoot::verify_for`.

// The scenario is a build with the third-party root switch.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::{Role, TrustError};

use crate::root_payload::signed_text_by;
use crate::third_party_root_payload::{
    ThirdPartyRoles, imported, imported_trust_roots, verify_for,
};

const LICENCE_TOKEN_PAYLOAD_TYPE: &str = "application/vnd.nolishido.licence+json";
const LICENCE_TOKEN: &str = "opaque licence token bytes";

#[test]
fn licence_token_signed_by_third_party_keys_is_refused() {
    let roles = ThirdPartyRoles::third_party();
    let trust_roots =
        imported_trust_roots(&roles).expect("the third-party root is imported with its id");
    let third_party = imported(&trust_roots).expect("the imported root is listed as third-party");
    let licence_token = signed_text_by(
        &[&roles.root, &roles.publishers, &roles.registry],
        LICENCE_TOKEN_PAYLOAD_TYPE,
        LICENCE_TOKEN,
    );

    let result = verify_for(third_party, Role::Licence, &licence_token);

    assert!(
        matches!(result, Err(TrustError::RoleOutOfScope(Role::Licence))),
        "expected RoleOutOfScope(Licence), got {result:?}"
    );
}
