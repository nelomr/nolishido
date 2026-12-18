// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Ids namespaced per trust root" (G12): publisher `acme` is listed with different
//! keys in the publishers lists of the Nolishido root and of an imported third-party root, each
//! list acquired against its own trust root; each acquired list gives its own keys for `acme`, and
//! the two full ids differ, each naming its trust root.

// The scenario is a build with the third-party root switch.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::{
    AcquiredPublishersList, AcquisitionContext, InMemorySeenVersions, MinimumVersions, PublisherId,
    TrustError, VerifiedRoot,
};

use crate::fake_clock::FakeClock;
use crate::publishers_list_payload::{publishers_list_listing_acme, verify_list};
use crate::root_payload::{PrimaryRoles, RootRole, THRESHOLD_ONE};
use crate::third_party_root_payload::{ThirdPartyRoles, imported, imported_trust_roots};

/// The bare publisher id listed under both trust roots.
const PUBLISHER: &str = "acme";

/// Before every root metadata and publishers list of the fixtures expires.
const UPDATE_STARTED_AT: u64 = 1_893_455_999;

/// Verifies `envelope` as a publishers list against `root` and acquires it against `root`.
fn acquired_under(
    envelope: &str,
    root: &VerifiedRoot,
    context: &AcquisitionContext<'_>,
) -> Result<AcquiredPublishersList, TrustError> {
    verify_list(envelope, root)?.acquire(root, context)
}

#[test]
fn same_publisher_id_under_two_roots_stays_distinct() {
    let primary_roles = PrimaryRoles::primary();
    let third_party_roles = ThirdPartyRoles::third_party();
    let trust_roots = imported_trust_roots(&third_party_roles)
        .expect("the third-party root is imported with its id");
    let primary_root = trust_roots.primary().root();
    let third_party_root = imported(&trust_roots)
        .expect("the imported root is listed as third-party")
        .root();
    let acme_under_primary = RootRole::new(&[0xe3], THRESHOLD_ONE);
    let acme_under_third_party = RootRole::new(&[0xe4], THRESHOLD_ONE);
    let clock = FakeClock::at(UPDATE_STARTED_AT);
    let no_version_seen = InMemorySeenVersions::default();
    let context =
        AcquisitionContext::new(&clock, &no_version_seen, MinimumVersions::new(None, None));
    let primary_list = acquired_under(
        &publishers_list_listing_acme(&acme_under_primary, &primary_roles.publishers),
        primary_root,
        &context,
    )
    .expect("the Nolishido root's publishers list is acquired against it");
    let third_party_list = acquired_under(
        &publishers_list_listing_acme(&acme_under_third_party, &third_party_roles.publishers),
        third_party_root,
        &context,
    )
    .expect("the third-party root's publishers list is acquired against it");
    let publisher = PublisherId::new(PUBLISHER.to_owned());

    let primary_publisher = primary_list.require_publisher(&publisher);
    let third_party_publisher = third_party_list.require_publisher(&publisher);
    let primary_full_id = primary_list.full_id(&publisher);
    let third_party_full_id = third_party_list.full_id(&publisher);

    assert!(
        primary_publisher.is_ok_and(|found| found.keys() == &acme_under_primary.role_keys()),
        "expected the Nolishido root's list to give its own keys for acme"
    );
    assert!(
        third_party_publisher
            .is_ok_and(|found| found.keys() == &acme_under_third_party.role_keys()),
        "expected the third-party root's list to give its own keys for acme"
    );
    assert_ne!(
        primary_full_id, third_party_full_id,
        "expected the two full ids to differ"
    );
    assert_eq!(
        primary_full_id.root(),
        primary_root.id(),
        "expected the full id under the Nolishido root to name it"
    );
    assert_eq!(
        third_party_full_id.root(),
        third_party_root.id(),
        "expected the full id under the third-party root to name it"
    );
    assert_eq!(primary_full_id.id(), &publisher);
    assert_eq!(third_party_full_id.id(), &publisher);
}
