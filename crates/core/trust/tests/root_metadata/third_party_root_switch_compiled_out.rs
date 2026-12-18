// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Third-party root switch compiled out" (G9): the runtime half of the feature-off
//! proof; the `compile_fail` doctest on `TrustRoots` shows the build offers no way to add a root.

// The scenario is a build without the third-party root switch.
#![cfg(not(feature = "third-party-roots"))]

use nolishido_trust::{RootKind, TrustRoots};

use crate::root_payload::{PrimaryRoles, ROOT_PAYLOAD_TYPE, verify};

#[test]
fn build_without_the_switch_cannot_add_a_root() {
    let roles = PrimaryRoles::primary();
    let primary = verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload()))
        .expect("the primary root metadata is trusted");
    let primary_id = primary.id().clone();
    let trust_roots = TrustRoots::new(primary).expect("the list of trust roots is built");

    let listed: Vec<_> = trust_roots
        .roots()
        .map(|root| (root.root().id().clone(), root.kind()))
        .collect();

    assert_eq!(listed, vec![(primary_id, RootKind::Primary)]);
}
