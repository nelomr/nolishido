// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Anti-rollback of metadata": a version "has been seen" when it is recorded through
//! the `SeenVersions` port under the trusted root and each key that signs; when a root rotation
//! follows, it is seen by acquiring the artefact under the earlier root. No embedded minimum; every
//! artefact that must pass expiry expires one second after `now`.

use std::convert::Infallible;

use nolishido_trust::{
    AcquiredPublishersList, AcquisitionContext, InMemorySeenVersions, KeyId, MetadataKind,
    MinimumVersions, Role, SeenVersions, TrustError, VerifiedRoot, Version, VersionedItem,
};
use serde_json::{Map, Value, json};

use crate::fake_clock::FakeClock;
use crate::publishers_list_payload::{
    LIST_EXPIRES_AT, ListedPublisher, publishers_list_payload, verify_list,
};
use crate::registry_index_payload::{
    ListedPack, PINNED_LIST_SHA256, PINNED_LIST_VERSION, pinned_publishers_list,
    registry_index_payload, verify_index,
};
use crate::signed_envelope::{
    PUBLISHERS_LIST_PAYLOAD_TYPE, REGISTRY_INDEX_PAYLOAD_TYPE, signed_by, signed_by_keys,
};
use crate::signing_key::SigningKey;
use crate::signing_key_set::{SigningKeySet, THRESHOLD_ONE, THRESHOLD_TWO};
use crate::trusted_root::RootRoles;
use crate::unreadable_seen_versions::UnreadableSeenVersions;
use crate::unwritable_seen_versions::UnwritableSeenVersions;
use crate::versions_seen_by_key::{record_each, seen_items};

/// One second before the trusted root and the default artefacts expire (all at `1_893_456_000`).
const NOW: u64 = LIST_EXPIRES_AT - 1;

/// The seeds of the keys that the rotation scenarios call `a`, `b`, `c` and `d`.
const A: u8 = 0x21;
const B: u8 = 0x22;
const C: u8 = 0x23;
const D: u8 = 0x24;

/// The items under which the gate keeps the versions of the publishers list signed by each
/// `publishers` key of `roles`, for the trusted `root`.
fn seen_lists(root: &VerifiedRoot, roles: &RootRoles) -> Vec<VersionedItem> {
    seen_items(root, MetadataKind::PublishersList, &roles.publishers)
}

/// An in-memory store in which `version` has been seen for each of `items`.
fn seen(items: &[VersionedItem], version: u64) -> Result<InMemorySeenVersions, TrustError> {
    let seen_versions = InMemorySeenVersions::default();
    record_each(&seen_versions, items, version)?;
    Ok(seen_versions)
}

/// Runs `acquisition` at `NOW` with `seen_versions`, under the trusted root, with no embedded
/// minimum.
fn acquiring_with<T>(
    seen_versions: &dyn SeenVersions,
    acquisition: impl FnOnce(&AcquisitionContext<'_>) -> T,
) -> T {
    let clock = FakeClock::at(NOW);
    let context = AcquisitionContext::new(&clock, seen_versions, MinimumVersions::new(None, None));
    acquisition(&context)
}

/// `members` with `name` set to `value`.
fn with_member(mut members: Map<String, Value>, name: &str, value: u64) -> Map<String, Value> {
    members.insert(name.to_owned(), json!(value));
    members
}

/// An envelope of publishers list `members`, signed by the `publishers` keys of `roles`.
fn signed_list(roles: &RootRoles, members: Map<String, Value>) -> String {
    signed_by(&[&roles.publishers], PUBLISHERS_LIST_PAYLOAD_TYPE, members)
}

/// The members of a publishers list version `version` listing `acme`.
fn list_version(version: u64) -> Map<String, Value> {
    with_member(
        publishers_list_payload(&[ListedPublisher::acme()]),
        "version",
        version,
    )
}

#[test]
fn rolled_back_publishers_list_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let seen_versions =
        seen(&seen_lists(&root, &roles), 7).expect("the in-memory store records the version");
    let list = verify_list(&signed_list(&roles, list_version(6)), &root)
        .expect("the publishers list is verified");

    let result =
        acquiring_with(&seen_versions, |context| list.acquire(&root, context)).map(|_| "acquired");

    assert!(
        matches!(
            result,
            Err(TrustError::Rollback(MetadataKind::PublishersList))
        ),
        "expected Rollback(PublishersList), got {result:?}"
    );
}

#[test]
fn rolled_back_registry_index_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let seen_versions = seen(
        &seen_items(&root, MetadataKind::RegistryIndex, &roles.registry),
        12,
    )
    .expect("the in-memory store records the version");
    let envelope = signed_by(
        &[&roles.registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        with_member(
            registry_index_payload(
                PINNED_LIST_VERSION,
                PINNED_LIST_SHA256,
                &[ListedPack::new("weather-station", 3, 0xab, 40_960)],
            ),
            "version",
            11,
        ),
    );
    let index =
        verify_index(&envelope, &root, &publishers_list).expect("the registry index is verified");

    let result =
        acquiring_with(&seen_versions, |context| index.acquire(&root, context)).map(|_| "acquired");

    assert!(
        matches!(
            result,
            Err(TrustError::Rollback(MetadataKind::RegistryIndex))
        ),
        "expected Rollback(RegistryIndex), got {result:?}"
    );
}

#[test]
fn equal_publishers_list_version_is_accepted() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let seen_versions =
        seen(&seen_lists(&root, &roles), 7).expect("the in-memory store records the version");
    let list = verify_list(&signed_list(&roles, list_version(7)), &root)
        .expect("the publishers list is verified");

    let result =
        acquiring_with(&seen_versions, |context| list.acquire(&root, context)).map(|_| "acquired");

    assert!(
        matches!(result, Ok("acquired")),
        "expected the publishers list to be acquired, got {result:?}"
    );
}

#[test]
fn version_is_recorded_only_after_every_gate_check() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let seen_versions =
        seen(&seen_lists(&root, &roles), 7).expect("the in-memory store records the version");
    let members = with_member(list_version(8), "expires_at", NOW);
    let list =
        verify_list(&signed_list(&roles, members), &root).expect("the publishers list is verified");

    let result =
        acquiring_with(&seen_versions, |context| list.acquire(&root, context)).map(|_| "acquired");

    assert!(
        matches!(
            result,
            Err(TrustError::Expired(MetadataKind::PublishersList))
        ),
        "expected Expired(PublishersList), got {result:?}"
    );
    for item in seen_lists(&root, &roles) {
        let highest = seen_versions.highest(&item);
        assert!(
            matches!(highest, Ok(Some(version)) if version == Version::new(7)),
            "expected the highest publishers list version seen to stay 7, got {highest:?}"
        );
    }
}

#[test]
fn unavailable_seen_versions_refuse_the_artefact() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let list = verify_list(&signed_list(&roles, list_version(7)), &root)
        .expect("the publishers list is verified");

    let result = acquiring_with(&UnreadableSeenVersions, |context| {
        list.acquire(&root, context)
    })
    .map(|_| "acquired");

    assert!(
        matches!(result, Err(TrustError::SeenVersionsUnavailable(_))),
        "expected SeenVersionsUnavailable, got {result:?}"
    );
}

#[test]
fn unwritable_seen_versions_refuse_the_artefact() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let list = verify_list(&signed_list(&roles, list_version(7)), &root)
        .expect("the publishers list is verified");

    let result = acquiring_with(&UnwritableSeenVersions, |context| {
        list.acquire(&root, context)
    })
    .map(|_| "acquired");

    assert!(
        matches!(result, Err(TrustError::SeenVersionsUnavailable(_))),
        "expected SeenVersionsUnavailable, got {result:?}"
    );
}

#[test]
fn acquired_version_raises_the_floor() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let seen_versions = InMemorySeenVersions::default();
    let version_8 = verify_list(&signed_list(&roles, list_version(8)), &root)
        .expect("the publishers list version 8 is verified");
    let version_7 = verify_list(&signed_list(&roles, list_version(7)), &root)
        .expect("the publishers list version 7 is verified");

    let first = acquiring_with(&seen_versions, |context| version_8.acquire(&root, context))
        .map(|_| "acquired");
    let then = acquiring_with(&seen_versions, |context| version_7.acquire(&root, context))
        .map(|_| "acquired");

    assert!(
        matches!(first, Ok("acquired")),
        "expected the publishers list version 8 to be acquired, got {first:?}"
    );
    assert!(
        matches!(
            then,
            Err(TrustError::Rollback(MetadataKind::PublishersList))
        ),
        "expected Rollback(PublishersList) for version 7, got {then:?}"
    );
}

#[test]
fn recording_a_lower_version_leaves_the_highest_seen_unchanged() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let items = seen_lists(&root, &roles);
    let seen_versions = seen(&items, 8).expect("the in-memory store records the version");

    record_each(&seen_versions, &items, 7).expect("the in-memory store records the version");

    for item in items {
        let highest = seen_versions.highest(&item);
        assert!(
            matches!(highest, Ok(Some(version)) if version == Version::new(8)),
            "expected the highest publishers list version seen to stay 8, got {highest:?}"
        );
    }
}

/// The gate's answer to publishers list version `version` signed by the key of each of `seeds`,
/// verified against `root` and acquired under it with `seen_versions`.
fn acquire_list(
    seen_versions: &InMemorySeenVersions,
    root: &VerifiedRoot,
    seeds: &[u8],
    version: u64,
) -> Result<&'static str, TrustError> {
    let envelope = signed_by_keys(seeds, PUBLISHERS_LIST_PAYLOAD_TYPE, list_version(version));
    let list = verify_list(&envelope, root)?;
    acquiring_with(seen_versions, |context| list.acquire(root, context)).map(|_| "acquired")
}

/// The gate's answer to registry index version `version` signed by the key of `seed`, pinning
/// `publishers_list`, verified against `root` and acquired under it with `seen_versions`.
fn acquire_index(
    seen_versions: &InMemorySeenVersions,
    root: &VerifiedRoot,
    publishers_list: &AcquiredPublishersList,
    seed: u8,
    version: u64,
) -> Result<&'static str, TrustError> {
    let members = registry_index_payload(PINNED_LIST_VERSION, PINNED_LIST_SHA256, &[]);
    let envelope = signed_by_keys(
        &[seed],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        with_member(members, "version", version),
    );
    let index = verify_index(&envelope, root, publishers_list)?;
    acquiring_with(seen_versions, |context| index.acquire(root, context)).map(|_| "acquired")
}

#[test]
fn publishers_list_signed_by_a_replaced_key_is_no_floor() {
    let roles = RootRoles::seeded_with_publishers(SigningKeySet::new(&[A, B], THRESHOLD_ONE));
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let seen_versions = InMemorySeenVersions::default();
    acquire_list(&seen_versions, &root, &[B], 7).expect("version 7 signed by b is acquired");
    acquire_list(&seen_versions, &root, &[A], 999).expect("version 999 signed by a is acquired");
    let rotated = roles
        .rotated_replacing_publishers(&root, &SigningKeySet::new(&[C, B], THRESHOLD_ONE))
        .expect("the rotation that replaces a by c is accepted");

    let version_6 = acquire_list(&seen_versions, &rotated, &[C], 6);
    let version_8 = acquire_list(&seen_versions, &rotated, &[C], 8);

    assert!(
        matches!(
            version_6,
            Err(TrustError::Rollback(MetadataKind::PublishersList))
        ),
        "expected Rollback(PublishersList) for version 6, got {version_6:?}"
    );
    assert!(
        matches!(version_8, Ok("acquired")),
        "expected version 8 to be acquired, got {version_8:?}"
    );
}

#[test]
fn registry_index_signed_by_a_replaced_key_is_no_floor() {
    const REPLACED: u8 = 0x31;
    const NEW: u8 = 0x32;
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let seen_versions = InMemorySeenVersions::default();
    acquire_index(&seen_versions, &root, &publishers_list, REPLACED, 999)
        .expect("version 999 signed by the replaced key is acquired");
    let rotated = roles
        .rotated_replacing_registry(&root, &SigningKeySet::new(&[NEW], THRESHOLD_ONE))
        .expect("the rotation that replaces the registry key is accepted");

    let result = acquire_index(&seen_versions, &rotated, &publishers_list, NEW, 12);

    assert!(
        matches!(result, Ok("acquired")),
        "expected version 12 to be acquired, got {result:?}"
    );
}

#[test]
fn floor_needs_the_threshold_of_the_current_keys() {
    let roles = RootRoles::seeded_with_publishers(SigningKeySet::new(&[A, B, C], THRESHOLD_TWO));
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let seen_versions = InMemorySeenVersions::default();
    acquire_list(&seen_versions, &root, &[A, C], 7)
        .expect("version 7 signed by a and c is acquired");
    acquire_list(&seen_versions, &root, &[A, B], 999)
        .expect("version 999 signed by a and b is acquired");
    let rotated = roles
        .rotated_replacing_publishers(&root, &SigningKeySet::new(&[D, B, C], THRESHOLD_TWO))
        .expect("the rotation that replaces a by d is accepted");

    let version_6 = acquire_list(&seen_versions, &rotated, &[C, D], 6);
    let version_7 = acquire_list(&seen_versions, &rotated, &[C, D], 7);

    assert!(
        matches!(
            version_6,
            Err(TrustError::Rollback(MetadataKind::PublishersList))
        ),
        "expected Rollback(PublishersList) for version 6, got {version_6:?}"
    );
    assert!(
        matches!(version_7, Ok("acquired")),
        "expected version 7 to be acquired, got {version_7:?}"
    );
}

#[test]
fn renewed_root_with_the_same_keys_keeps_the_floor() {
    let roles = RootRoles::seeded_with_publishers(SigningKeySet::new(&[A, B], THRESHOLD_TWO));
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let seen_versions = InMemorySeenVersions::default();
    acquire_list(&seen_versions, &root, &[A, B], 7).expect("version 7 is acquired");
    let renewed = roles
        .rotated_keeping_every_role(&root)
        .expect("the rotation that keeps the keys is accepted");

    let result = acquire_list(&seen_versions, &renewed, &[A, B], 6);

    assert!(
        matches!(
            result,
            Err(TrustError::Rollback(MetadataKind::PublishersList))
        ),
        "expected Rollback(PublishersList), got {result:?}"
    );
}

#[test]
fn role_that_the_current_root_does_not_delegate_refuses_the_artefact() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let list = verify_list(&signed_list(&roles, list_version(7)), &root)
        .expect("the publishers list is verified");
    let rotated = roles
        .rotated_dropping_publishers(&root)
        .expect("the rotation that drops the publishers role is accepted");

    let result = acquiring_with(&InMemorySeenVersions::default(), |context| {
        list.acquire(&rotated, context)
    })
    .map(|_| "acquired");

    assert!(
        matches!(result, Err(TrustError::RoleNotListed(Role::Publishers))),
        "expected RoleNotListed(Publishers), got {result:?}"
    );
}

/// The floor of `keys` when the key of `A` has reached version 999 and that of `B` has reached
/// `version_of_b`.
fn floor_of(keys: &SigningKeySet, version_of_b: Option<u64>) -> Option<Version> {
    let key_of_a = KeyId::new(SigningKey::new(A).declared_id().to_owned());
    let highest = |key: &KeyId| {
        let version = if *key == key_of_a {
            Some(999)
        } else {
            version_of_b
        };
        Ok::<_, Infallible>(version.map(Version::new))
    };
    let Ok(floor) = keys.role_keys().version_floor(highest);
    floor
}

#[test]
fn key_listed_twice_counts_once_for_the_floor() {
    let floor = floor_of(&SigningKeySet::new(&[A, A, B], THRESHOLD_TWO), Some(7));

    assert_eq!(floor, Some(Version::new(7)));
}

#[test]
fn fewer_keys_with_a_version_than_the_threshold_give_no_floor() {
    let floor = floor_of(&SigningKeySet::new(&[A, B], THRESHOLD_TWO), None);

    assert_eq!(floor, None);
}
