// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Verification against a list of trust roots", its crate-level scenario with test keys
//! (the official-build part is deferred, Gap B): the Nolishido root and another trust root delegate
//! roles of distinct keys.

use nolishido_trust::{TrustError, TrustRoots};

use crate::publishers_list_payload::{publishers_list_signed_by, verify_list};
use crate::root_payload::{PrimaryRoles, ROOT_PAYLOAD_TYPE, verify};

#[test]
fn verifier_given_only_the_nolishido_root_refuses_packs_of_another_root() {
    let (nolishido_roles, other_roles) = (PrimaryRoles::primary(), PrimaryRoles::successor());
    let nolishido =
        verify(&nolishido_roles.signed_by_root(ROOT_PAYLOAD_TYPE, nolishido_roles.payload()))
            .expect("the Nolishido root metadata is trusted");
    let trust_roots =
        TrustRoots::new(nolishido).expect("the Nolishido root is the primary root of the list");
    let other_root = verify(&other_roles.signed_by_root(ROOT_PAYLOAD_TYPE, other_roles.payload()))
        .expect("the other trust root's metadata is correctly signed");
    // The publishers list naming the pack's publisher, listed under the other trust root.
    let pack_publishers = publishers_list_signed_by(&other_roles.publishers);
    verify_list(&pack_publishers, &other_root)
        .expect("the pack's publishers list is valid under the other trust root");

    let result = verify_list(&pack_publishers, trust_roots.primary().root()).map(|_| "verified");

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
}
