// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Embedded minimum versions": the build's minimums reach the gate through
//! `MinimumVersions`; the trusted root, the publishers list and the registry index expire one
//! second after `now`. A version "has been seen" when it is recorded through the `SeenVersions`
//! port under the trusted root and each key that signs, or, when a root rotation follows, by acquiring
//! the artefact under the earlier root.

use nolishido_trust::{
    AcquisitionContext, InMemorySeenVersions, MetadataKind, MinimumVersions, TrustError,
    VerifiedRoot, Version,
};
use serde_json::json;

use crate::fake_clock::FakeClock;
use crate::publishers_list_payload::{
    LIST_EXPIRES_AT, ListedPublisher, publishers_list_payload, verify_list,
};
use crate::registry_index_payload::{
    ListedPack, PINNED_LIST_SHA256, PINNED_LIST_VERSION, pinned_publishers_list,
    registry_index_payload, verify_index,
};
use crate::signed_envelope::{
    PUBLISHERS_LIST_PAYLOAD_TYPE, REGISTRY_INDEX_PAYLOAD_TYPE, signed_by,
};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_TWO};
use crate::trusted_root::RootRoles;
use crate::versions_seen_by_key::{record_each, seen_items};

/// A version of the publishers list and one of the registry index.
struct MetadataVersions {
    publishers_list: u64,
    registry_index: u64,
}

/// The gate's answer to each metadata kind of `presented`, correctly signed and unexpired, in a
/// build embedding the minimums `embedded` once the versions `seen` have been seen: the publishers
/// list, then the registry index.
fn acquired_with_both_floors(
    embedded: &MetadataVersions,
    seen: &MetadataVersions,
    presented: &MetadataVersions,
) -> Result<[Result<&'static str, TrustError>; 2], TrustError> {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root()?;
    let mut list = publishers_list_payload(&[ListedPublisher::acme()]);
    list.insert("version".to_owned(), json!(presented.publishers_list));
    let list = signed_by(&[&roles.publishers], PUBLISHERS_LIST_PAYLOAD_TYPE, list);
    let mut index = registry_index_payload(PINNED_LIST_VERSION, PINNED_LIST_SHA256, &[]);
    index.insert("version".to_owned(), json!(presented.registry_index));
    let index = signed_by(&[&roles.registry], REGISTRY_INDEX_PAYLOAD_TYPE, index);
    let list = verify_list(&list, &root)?;
    let index = verify_index(&index, &root, &pinned_publishers_list(&roles, &root)?)?;
    let seen_versions = InMemorySeenVersions::default();
    let seen_lists = seen_items(&root, MetadataKind::PublishersList, &roles.publishers);
    let seen_indexes = seen_items(&root, MetadataKind::RegistryIndex, &roles.registry);
    record_each(&seen_versions, &seen_lists, seen.publishers_list)?;
    record_each(&seen_versions, &seen_indexes, seen.registry_index)?;
    let minimums = MinimumVersions::new(
        Some(Version::new(embedded.publishers_list)),
        Some(Version::new(embedded.registry_index)),
    );
    let clock = FakeClock::at(LIST_EXPIRES_AT - 1);
    let context = AcquisitionContext::new(&clock, &seen_versions, minimums);
    Ok([
        list.acquire(&root, &context).map(|_| "acquired"),
        index.acquire(&root, &context).map(|_| "acquired"),
    ])
}

/// Whether `answers` refuse the publishers list and the registry index, each as a rollback.
fn both_refused_as_rollback(answers: &[Result<&'static str, TrustError>; 2]) -> bool {
    matches!(
        answers,
        [
            Err(TrustError::Rollback(MetadataKind::PublishersList)),
            Err(TrustError::Rollback(MetadataKind::RegistryIndex)),
        ]
    )
}

#[test]
fn fresh_install_refuses_metadata_below_the_embedded_minimum() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let mut members = publishers_list_payload(&[ListedPublisher::acme()]);
    members.insert("version".to_owned(), json!(4));
    let envelope = signed_by(&[&roles.publishers], PUBLISHERS_LIST_PAYLOAD_TYPE, members);
    let list = verify_list(&envelope, &root).expect("the publishers list is verified");
    let clock = FakeClock::at(LIST_EXPIRES_AT - 1);
    let no_version_seen = InMemorySeenVersions::default();
    let context = AcquisitionContext::new(
        &clock,
        &no_version_seen,
        MinimumVersions::new(Some(Version::new(5)), None),
    );

    let result = list.acquire(&root, &context).map(|_| "acquired");

    assert!(
        matches!(
            result,
            Err(TrustError::Rollback(MetadataKind::PublishersList))
        ),
        "expected Rollback(PublishersList), got {result:?}"
    );
}

#[test]
fn fresh_install_refuses_a_registry_index_below_the_embedded_minimum() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let mut members = registry_index_payload(
        PINNED_LIST_VERSION,
        PINNED_LIST_SHA256,
        &[ListedPack::new("weather-station", 3, 0xab, 40_960)],
    );
    members.insert("version".to_owned(), json!(9));
    let envelope = signed_by(&[&roles.registry], REGISTRY_INDEX_PAYLOAD_TYPE, members);
    let index =
        verify_index(&envelope, &root, &publishers_list).expect("the registry index is verified");
    let clock = FakeClock::at(LIST_EXPIRES_AT - 1);
    let no_version_seen = InMemorySeenVersions::default();
    let context = AcquisitionContext::new(
        &clock,
        &no_version_seen,
        MinimumVersions::new(None, Some(Version::new(10))),
    );

    let result = index.acquire(&root, &context).map(|_| "acquired");

    assert!(
        matches!(
            result,
            Err(TrustError::Rollback(MetadataKind::RegistryIndex))
        ),
        "expected Rollback(RegistryIndex), got {result:?}"
    );
}

#[test]
fn metadata_between_the_embedded_minimum_and_a_higher_version_seen_is_refused() {
    let embedded = MetadataVersions {
        publishers_list: 5,
        registry_index: 10,
    };
    let seen = MetadataVersions {
        publishers_list: 7,
        registry_index: 12,
    };
    let presented = MetadataVersions {
        publishers_list: 6,
        registry_index: 11,
    };

    let answers = acquired_with_both_floors(&embedded, &seen, &presented)
        .expect("the signed metadata is verified and the versions seen are recorded");

    assert!(
        both_refused_as_rollback(&answers),
        "expected Rollback(PublishersList) and Rollback(RegistryIndex), got {answers:?}"
    );
}

#[test]
fn metadata_between_the_version_seen_and_a_higher_embedded_minimum_is_refused() {
    let embedded = MetadataVersions {
        publishers_list: 7,
        registry_index: 12,
    };
    let seen = MetadataVersions {
        publishers_list: 5,
        registry_index: 10,
    };
    let presented = MetadataVersions {
        publishers_list: 6,
        registry_index: 11,
    };

    let answers = acquired_with_both_floors(&embedded, &seen, &presented)
        .expect("the signed metadata is verified and the versions seen are recorded");

    assert!(
        both_refused_as_rollback(&answers),
        "expected Rollback(PublishersList) and Rollback(RegistryIndex), got {answers:?}"
    );
}

/// The gate's answer to publishers list version `version`, signed by a threshold of `publishers`,
/// verified against `root` and acquired under it with `context`.
fn acquire_list(
    context: &AcquisitionContext<'_>,
    root: &VerifiedRoot,
    publishers: &SigningKeySet,
    version: u64,
) -> Result<&'static str, TrustError> {
    let mut members = publishers_list_payload(&[ListedPublisher::acme()]);
    members.insert("version".to_owned(), json!(version));
    let envelope = signed_by(&[publishers], PUBLISHERS_LIST_PAYLOAD_TYPE, members);
    verify_list(&envelope, root)?
        .acquire(root, context)
        .map(|_| "acquired")
}

#[test]
fn embedded_minimum_holds_after_the_keys_are_replaced() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let clock = FakeClock::at(LIST_EXPIRES_AT - 1);
    let seen_versions = InMemorySeenVersions::default();
    let context = AcquisitionContext::new(
        &clock,
        &seen_versions,
        MinimumVersions::new(Some(Version::new(5)), None),
    );
    acquire_list(&context, &root, &roles.publishers, 7).expect("version 7 is acquired");
    let new_keys = SigningKeySet::new(&[0x23, 0x24], THRESHOLD_TWO);
    let rotated = roles
        .rotated_replacing_publishers(&root, &new_keys)
        .expect("the rotation that replaces every publishers key is accepted");

    let version_4 = acquire_list(&context, &rotated, &new_keys, 4);
    let version_5 = acquire_list(&context, &rotated, &new_keys, 5);

    assert!(
        matches!(
            version_4,
            Err(TrustError::Rollback(MetadataKind::PublishersList))
        ),
        "expected Rollback(PublishersList) for version 4, got {version_4:?}"
    );
    assert!(
        matches!(version_5, Ok("acquired")),
        "expected version 5 to be acquired, got {version_5:?}"
    );
}
