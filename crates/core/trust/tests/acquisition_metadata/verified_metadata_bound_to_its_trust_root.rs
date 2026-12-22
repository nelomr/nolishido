// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Verified metadata bound to its trust root": two trusted roots whose
//! `root` keys differ and that delegate the same `publishers` and `registry` keys, so only the trust
//! root id tells their artefacts apart; every acquisition runs one second before the trusted roots
//! and the artefacts expire, with no version seen and no embedded minimum. A publishers list also
//! stays valid across a rotation only while a threshold of the current keys is among its signers.

use nolishido_trust::{
    AcquisitionContext, AwsLcSha256, InMemorySeenVersions, MetadataKind, MinimumVersions,
    SeenVersions, TrustError,
};

use crate::fake_clock::FakeClock;
use crate::publishers_list_payload::{ListedPublisher, publishers_list_payload, verify_list};
use crate::registry_index_payload::{
    ListedPack, PINNED_LIST_SHA256, PINNED_LIST_VERSION, pinned_publishers_list,
    registry_index_payload, verify_index,
};
use crate::signed_envelope::{
    PUBLISHERS_LIST_PAYLOAD_TYPE, REGISTRY_INDEX_PAYLOAD_TYPE, signed_by, signed_by_keys,
};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_TWO};
use crate::trusted_root::{ROOT_EXPIRES_AT, RootRoles};
use crate::versions_seen_by_key::seen_items;

const TRUSTED_VERSION: u64 = 3;
const NEXT_VERSION: u64 = 4;

/// Runs `acquisition` one second before the trusted roots expire, with no version seen and no
/// embedded minimum.
fn acquiring<T>(acquisition: impl FnOnce(&AcquisitionContext<'_>) -> T) -> T {
    acquiring_with(&InMemorySeenVersions::default(), acquisition)
}

/// Runs `acquisition` one second before the trusted roots expire, with `seen_versions` and no
/// embedded minimum.
fn acquiring_with<T>(
    seen_versions: &dyn SeenVersions,
    acquisition: impl FnOnce(&AcquisitionContext<'_>) -> T,
) -> T {
    let clock = FakeClock::at(ROOT_EXPIRES_AT - 1);
    let context = AcquisitionContext::new(&clock, seen_versions, MinimumVersions::new(None, None));
    acquisition(&context)
}

/// An envelope of a publishers list listing `acme`, signed by the `publishers` keys.
fn signed_list(publishers: &SigningKeySet) -> String {
    signed_by(
        &[publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        publishers_list_payload(&[ListedPublisher::acme()]),
    )
}

/// An envelope of a registry index pinning the pinned publishers list, signed by the `registry`
/// keys.
fn signed_index(registry: &SigningKeySet) -> String {
    signed_by(
        &[registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        registry_index_payload(
            PINNED_LIST_VERSION,
            PINNED_LIST_SHA256,
            &[ListedPack::new("weather-station", 3, 0xab, 40_960)],
        ),
    )
}

#[test]
fn publishers_list_verified_against_another_root_is_refused_at_acquisition() {
    let (first_roles, second_roles) = (
        RootRoles::seeded(),
        RootRoles::seeded_with_another_root_key(),
    );
    let first = first_roles
        .trusted_root()
        .expect("the first root metadata is trusted");
    let second = second_roles
        .trusted_root()
        .expect("the second root metadata is trusted");
    let list = verify_list(&signed_list(&first_roles.publishers), &first)
        .expect("the publishers list is verified against the first root");

    let result = acquiring(|context| list.acquire(&second, context)).map(|_| "acquired");

    assert!(
        matches!(result, Err(TrustError::RootMismatch)),
        "expected RootMismatch, got {result:?}"
    );
}

#[test]
fn registry_index_verified_against_another_root_is_refused_at_acquisition() {
    let (first_roles, second_roles) = (
        RootRoles::seeded(),
        RootRoles::seeded_with_another_root_key(),
    );
    let first = first_roles
        .trusted_root()
        .expect("the first root metadata is trusted");
    let second = second_roles
        .trusted_root()
        .expect("the second root metadata is trusted");
    let publishers_list = pinned_publishers_list(&first_roles, &first)
        .expect("the pinned publishers list is acquired under the first root");
    let index = verify_index(
        &signed_index(&first_roles.registry),
        &first,
        &publishers_list,
    )
    .expect("the registry index is verified against the first root");

    let result = acquiring(|context| index.acquire(&second, context)).map(|_| "acquired");

    assert!(
        matches!(result, Err(TrustError::RootMismatch)),
        "expected RootMismatch, got {result:?}"
    );
}

#[test]
fn registry_index_against_a_publishers_list_acquired_under_another_root_is_refused() {
    let (first_roles, second_roles) = (
        RootRoles::seeded(),
        RootRoles::seeded_with_another_root_key(),
    );
    let first = first_roles
        .trusted_root()
        .expect("the first root metadata is trusted");
    let second = second_roles
        .trusted_root()
        .expect("the second root metadata is trusted");
    let publishers_list = pinned_publishers_list(&first_roles, &first)
        .expect("the pinned publishers list is acquired under the first root");

    let result = verify_index(
        &signed_index(&second_roles.registry),
        &second,
        &publishers_list,
    )
    .map(|_| "verified");

    assert!(
        matches!(result, Err(TrustError::RootMismatch)),
        "expected RootMismatch, got {result:?}"
    );
}

#[test]
fn acquired_registry_index_paired_with_a_publishers_list_of_another_root_is_refused() {
    let (first_roles, second_roles) = (
        RootRoles::seeded(),
        RootRoles::seeded_with_another_root_key(),
    );
    let first = first_roles
        .trusted_root()
        .expect("the first root metadata is trusted");
    let second = second_roles
        .trusted_root()
        .expect("the second root metadata is trusted");
    let pinned_list = pinned_publishers_list(&first_roles, &first)
        .expect("the pinned publishers list is acquired under the first root");
    let index = verify_index(&signed_index(&first_roles.registry), &first, &pinned_list)
        .expect("the registry index is verified against the first root");
    let acquired = acquiring(|context| index.acquire(&first, context))
        .expect("the registry index passes the acquisition gate under the first root");
    // The same version and payload bytes as the pinned list, acquired under the second root.
    let other_root_list = pinned_publishers_list(&second_roles, &second)
        .expect("the pinned publishers list is acquired under the second root");

    let result = acquired.require_pinned_list(&other_root_list, &AwsLcSha256);

    assert!(
        matches!(result, Err(TrustError::RootMismatch)),
        "expected RootMismatch, got {result:?}"
    );
}

#[test]
fn rotated_root_keeps_its_id() {
    let (old_roles, new_roles) = (
        RootRoles::seeded(),
        RootRoles::seeded_with_another_root_key(),
    );
    let version_3 = old_roles
        .trusted_root_at_version(TRUSTED_VERSION)
        .expect("root metadata version 3 is trusted");
    let list = verify_list(&signed_list(&old_roles.publishers), &version_3)
        .expect("the publishers list is verified against root version 3");

    let version_4 = new_roles
        .rotated_from(&version_3, &old_roles, NEXT_VERSION)
        .expect("root metadata version 4 is accepted by rotation");
    let result = acquiring(|context| list.acquire(&version_4, context)).map(|_| "acquired");

    assert_eq!(version_4.id(), version_3.id());
    assert!(
        matches!(result, Ok("acquired")),
        "expected the publishers list to be acquired with root version 4, got {result:?}"
    );
}

#[test]
fn publishers_list_whose_signers_were_replaced_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let list = verify_list(&signed_list(&roles.publishers), &root)
        .expect("the publishers list is verified");
    let new_keys = SigningKeySet::new(&[0x23, 0x24], THRESHOLD_TWO);
    let rotated = roles
        .rotated_replacing_publishers(&root, &new_keys)
        .expect("the rotation that replaces every key that signed is accepted");
    let seen_versions = InMemorySeenVersions::default();

    let result = acquiring_with(&seen_versions, |context| list.acquire(&rotated, context))
        .map(|_| "acquired");

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
    for keys in [&roles.publishers, &new_keys] {
        for item in seen_items(&rotated, MetadataKind::PublishersList, keys) {
            let highest = seen_versions.highest(&item);
            assert!(
                matches!(highest, Ok(None)),
                "expected no version recorded, got {highest:?}"
            );
        }
    }
}

#[test]
fn publishers_list_that_keeps_a_threshold_of_signers_is_accepted() {
    const A: u8 = 0x21;
    const B: u8 = 0x22;
    const C: u8 = 0x23;
    const D: u8 = 0x24;
    let roles = RootRoles::seeded_with_publishers(SigningKeySet::new(&[A, B, C], THRESHOLD_TWO));
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let envelope = signed_by_keys(
        &[A, B, C],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        publishers_list_payload(&[ListedPublisher::acme()]),
    );
    let list = verify_list(&envelope, &root).expect("the publishers list is verified");
    let rotated = roles
        .rotated_replacing_publishers(&root, &SigningKeySet::new(&[D, B, C], THRESHOLD_TWO))
        .expect("the rotation that replaces a by d is accepted");

    let result = acquiring(|context| list.acquire(&rotated, context)).map(|_| "acquired");

    assert!(
        matches!(result, Ok("acquired")),
        "expected the publishers list to be acquired, got {result:?}"
    );
}
