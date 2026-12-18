// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Anti-rollback of metadata": a version "has been seen" when it is recorded through
//! the `SeenVersions` port under the trusted root (G20); no embedded minimum; every artefact that
//! must pass expiry expires one second after `now` (design.md, G8).

use nolishido_trust::{
    AcquisitionContext, InMemorySeenVersions, MetadataKind, MinimumVersions, SeenVersions,
    SeenVersionsUnavailable, TrustError, VerifiedRoot, Version, VersionedItem,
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
    PUBLISHERS_LIST_PAYLOAD_TYPE, REGISTRY_INDEX_PAYLOAD_TYPE, signed_by,
};
use crate::trusted_root::RootRoles;
use crate::unreadable_seen_versions::UnreadableSeenVersions;
use crate::unwritable_seen_versions::UnwritableSeenVersions;

/// One second before the trusted root and the default artefacts expire (all at `1_893_456_000`).
const NOW: u64 = LIST_EXPIRES_AT - 1;

/// The key under which the gate keeps the highest `kind` version seen for the trusted `root`: its
/// trust root id.
fn seen_item(root: &VerifiedRoot, kind: MetadataKind) -> VersionedItem {
    VersionedItem::Metadata {
        root: root.id().clone(),
        kind,
    }
}

/// An in-memory store in which `kind` version `version` has been seen under the trusted `root`.
fn seen(
    root: &VerifiedRoot,
    kind: MetadataKind,
    version: u64,
) -> Result<InMemorySeenVersions, SeenVersionsUnavailable> {
    let seen_versions = InMemorySeenVersions::default();
    seen_versions.record(&seen_item(root, kind), Version::new(version))?;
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
    let seen_versions = seen(&root, MetadataKind::PublishersList, 7)
        .expect("the in-memory store records the version");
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
    let seen_versions = seen(&root, MetadataKind::RegistryIndex, 12)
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
    let seen_versions = seen(&root, MetadataKind::PublishersList, 7)
        .expect("the in-memory store records the version");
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
    let seen_versions = seen(&root, MetadataKind::PublishersList, 7)
        .expect("the in-memory store records the version");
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
    let highest = seen_versions.highest(&seen_item(&root, MetadataKind::PublishersList));
    assert!(
        matches!(highest, Ok(Some(version)) if version == Version::new(7)),
        "expected the highest publishers list version seen to stay 7, got {highest:?}"
    );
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
    let root = RootRoles::seeded()
        .trusted_root()
        .expect("the root metadata is trusted");
    let seen_versions = seen(&root, MetadataKind::PublishersList, 8)
        .expect("the in-memory store records the version");

    seen_versions
        .record(
            &seen_item(&root, MetadataKind::PublishersList),
            Version::new(7),
        )
        .expect("the in-memory store records the version");

    let highest = seen_versions.highest(&seen_item(&root, MetadataKind::PublishersList));
    assert!(
        matches!(highest, Ok(Some(version)) if version == Version::new(8)),
        "expected the highest publishers list version seen to stay 8, got {highest:?}"
    );
}
