// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Third-party keys never rotate the Nolishido root" (G8): a trust root rotates only
//! itself, through `VerifiedRoot::rotate`, which accepts root N+1 only under root N's own `root`
//! keys and keeps root N's trust root id. The trusted Nolishido root and the imported third-party
//! root are both at version 1.

// The scenarios are a build with the third-party root switch.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::{TrustError, Version};

use crate::root_payload::{PrimaryRoles, ROOT_PAYLOAD_TYPE, rotate, signed_by};
use crate::third_party_root_payload::{ThirdPartyRoles, imported, imported_trust_roots};

const NEXT_VERSION: u64 = 2;

#[test]
fn nolishido_root_rotation_signed_by_third_party_keys_is_refused() {
    let third_party = ThirdPartyRoles::third_party();
    let trust_roots =
        imported_trust_roots(&third_party).expect("the third-party root is imported with its id");
    assert!(
        imported(&trust_roots).is_some(),
        "the imported root is listed as third-party"
    );
    let nolishido_next = PrimaryRoles {
        root: ThirdPartyRoles::third_party().root,
        ..PrimaryRoles::primary()
    };
    let envelope = third_party.signed(nolishido_next.payload_at(NEXT_VERSION));

    let result = rotate(trust_roots.primary().root(), &envelope);

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
}

#[test]
fn third_party_root_rotates_itself() {
    let (old, new) = (ThirdPartyRoles::third_party(), ThirdPartyRoles::successor());
    let trust_roots =
        imported_trust_roots(&old).expect("the third-party root is imported with its id");
    let third_party = imported(&trust_roots).expect("the imported root is listed as third-party");
    let primary = trust_roots.primary().root();
    assert_ne!(
        third_party.root().id(),
        primary.id(),
        "two distinct trust roots"
    );
    let envelope = signed_by(
        &[&old.root, &new.root],
        ROOT_PAYLOAD_TYPE,
        new.payload_at(NEXT_VERSION),
    );

    let result = rotate(third_party.root(), &envelope);
    let as_nolishido = rotate(primary, &envelope);

    let rotated =
        result.expect("the third-party root rotation signed by both key sets is accepted");
    assert_eq!(rotated.version(), Version::new(NEXT_VERSION));
    assert_eq!(
        rotated.id(),
        third_party.root().id(),
        "the rotated root keeps the third-party root's id"
    );
    assert!(
        matches!(as_nolishido, Err(TrustError::ThresholdNotMet)),
        "expected the same rotation refused for the Nolishido root, got {as_nolishido:?}"
    );
}
