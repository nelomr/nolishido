// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Registry index pins the publishers list": registry indexes verified against the
//! pinned publishers list version 7, acquired through the gate first (R12); the acquired index
//! passes the gate one second before the trusted root and the index expire, with no version seen
//! and no embedded minimum (design.md, G8).

use nolishido_trust::{
    AcquisitionContext, InMemorySeenVersions, MalformedReason, MinimumVersions, Role, TrustError,
    TrustRootId,
};
use serde_json::{Map, Value, json};

use crate::fake_clock::FakeClock;
use crate::registry_index_payload::{
    ListedPack, PINNED_LIST_SHA256, PINNED_LIST_VERSION, pinned_publishers_list,
    registry_index_payload, verify_index, verify_index_digesting_with,
};
use crate::signed_envelope::{
    PUBLISHERS_LIST_PAYLOAD_TYPE, REGISTRY_INDEX_PAYLOAD_TYPE, signed_by,
};
use crate::trusted_root::{ROOT_EXPIRES_AT, RootRoles};
use crate::unavailable_digest::UnavailableDigest;

/// `PINNED_LIST_SHA256` with its last hex digit changed.
const OTHER_SHA256: &str = "3f72e8b4af3e3a22dce345d64141e02428e2718c6e2b666971b999fd50dad88b";

fn weather_station() -> ListedPack {
    ListedPack::new("weather-station", 3, 0xab, 40_960)
}

fn field_notes() -> ListedPack {
    ListedPack::new("field-notes", 1, 0xcd, 1_024)
}

/// The members of a registry index pinning the pinned publishers list and listing
/// `weather-station` with `sha256` as the text of its hash.
fn listing_a_pack_hashed_as(sha256: &str) -> Map<String, Value> {
    let mut members = registry_index_payload(
        PINNED_LIST_VERSION,
        PINNED_LIST_SHA256,
        &[weather_station()],
    );
    members["packs"][0]["sha256"] = json!(sha256);
    members
}

#[test]
fn registry_index_pinning_the_acquired_publishers_list_is_accepted() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let packs = [weather_station(), field_notes()];
    let envelope = signed_by(
        &[&roles.registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        registry_index_payload(PINNED_LIST_VERSION, PINNED_LIST_SHA256, &packs),
    );

    let result = verify_index(&envelope, &root, &publishers_list);

    let index = result.expect("a registry index pinning the acquired publishers list is accepted");
    for pack in &packs {
        let entry = index
            .pack(&pack.id())
            .expect("every pack of the index is available");
        assert_eq!(entry.id(), &pack.id());
        assert_eq!(entry.version(), pack.version());
        assert_eq!(entry.sha256(), pack.sha256());
        assert_eq!(entry.size(), pack.size());
    }
}

#[test]
fn registry_index_pinning_another_publishers_list_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    // Version 6 with the hash of the acquired version 7, so only the pinned version differs.
    let envelope = signed_by(
        &[&roles.registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        registry_index_payload(6, PINNED_LIST_SHA256, &[weather_station()]),
    );

    let result = verify_index(&envelope, &root, &publishers_list).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::PinMismatch)),
        "expected PinMismatch, got {result:?}"
    );
}

#[test]
fn registry_index_pinning_a_different_hash_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let envelope = signed_by(
        &[&roles.registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        registry_index_payload(PINNED_LIST_VERSION, OTHER_SHA256, &[weather_station()]),
    );

    let result = verify_index(&envelope, &root, &publishers_list).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::PinMismatch)),
        "expected PinMismatch, got {result:?}"
    );
}

#[test]
fn registry_index_against_a_root_without_the_registry_role_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles
        .trusted_root_without(Role::Registry)
        .expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let envelope = signed_by(
        &[&roles.registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        registry_index_payload(
            PINNED_LIST_VERSION,
            PINNED_LIST_SHA256,
            &[weather_station()],
        ),
    );

    let result = verify_index(&envelope, &root, &publishers_list).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::RoleNotListed(Role::Registry))),
        "expected RoleNotListed(Registry), got {result:?}"
    );
}

#[test]
fn registry_index_with_another_payload_type_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let envelope = signed_by(
        &[&roles.registry],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        registry_index_payload(
            PINNED_LIST_VERSION,
            PINNED_LIST_SHA256,
            &[weather_station()],
        ),
    );

    let result = verify_index(&envelope, &root, &publishers_list).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::WrongPayloadType)),
        "expected WrongPayloadType, got {result:?}"
    );
}

#[test]
fn registry_index_repeating_a_pack_id_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let newer = ListedPack::new("weather-station", 4, 0xef, 512);
    let envelope = signed_by(
        &[&roles.registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        registry_index_payload(
            PINNED_LIST_VERSION,
            PINNED_LIST_SHA256,
            &[weather_station(), newer],
        ),
    );

    let result = verify_index(&envelope, &root, &publishers_list).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::Malformed(MalformedReason::Shape))),
        "expected Malformed(Shape), got {result:?}"
    );
}

#[test]
fn registry_index_with_a_malformed_hash_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let cases = [
        ("upper case", "AB".repeat(32)),
        ("31 bytes, 62 characters", "ab".repeat(31)),
    ];

    let not_refused_as_malformed: Vec<(&str, Result<&str, TrustError>)> = cases
        .iter()
        .map(|(case, sha256)| {
            let envelope = signed_by(
                &[&roles.registry],
                REGISTRY_INDEX_PAYLOAD_TYPE,
                listing_a_pack_hashed_as(sha256),
            );
            let result = verify_index(&envelope, &root, &publishers_list).map(|_| "accepted");
            (*case, result)
        })
        .filter(|(_, result)| !matches!(result, Err(TrustError::Malformed(MalformedReason::Shape))))
        .collect();

    assert!(
        not_refused_as_malformed.is_empty(),
        "expected Malformed(Shape) for every malformed hash, got {not_refused_as_malformed:?}"
    );
}

#[test]
fn unavailable_digest_refuses_the_registry_index() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let envelope = signed_by(
        &[&roles.registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        registry_index_payload(
            PINNED_LIST_VERSION,
            PINNED_LIST_SHA256,
            &[weather_station()],
        ),
    );

    let result =
        verify_index_digesting_with(&envelope, &root, &publishers_list, &UnavailableDigest)
            .map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::DigestUnavailable)),
        "expected DigestUnavailable, got {result:?}"
    );
}

#[test]
fn acquired_registry_index_looks_up_its_packs() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let listed = weather_station();
    let envelope = signed_by(
        &[&roles.registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        registry_index_payload(
            PINNED_LIST_VERSION,
            PINNED_LIST_SHA256,
            &[weather_station()],
        ),
    );
    let index =
        verify_index(&envelope, &root, &publishers_list).expect("the registry index is verified");
    let clock = FakeClock::at(ROOT_EXPIRES_AT - 1);
    let no_version_seen = InMemorySeenVersions::default();
    let context = AcquisitionContext::new(
        &clock,
        &no_version_seen,
        TrustRootId::new("trusted-root".to_owned()),
        MinimumVersions::new(None, None),
    );
    let acquired = index
        .acquire(&root, &context)
        .expect("the registry index passes the acquisition gate");

    let entry = acquired.pack(&listed.id());
    let unlisted = acquired.pack(&field_notes().id());

    let entry = entry.expect("the listed pack is found");
    assert_eq!(entry.version(), listed.version());
    assert_eq!(entry.sha256(), listed.sha256());
    assert_eq!(entry.size(), listed.size());
    assert!(
        unlisted.is_none(),
        "expected the unlisted pack not to be found, got {unlisted:?}"
    );
}
