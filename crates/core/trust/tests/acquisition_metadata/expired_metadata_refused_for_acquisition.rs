// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Expired metadata refused for acquisition": in each expired scenario only one
//! artefact is expired, at `now == expires_at`, and every other one expires one second after `now`
//! (design.md, G8); expiry is judged at the update start time, whatever the clock reads later (R8).

use nolishido_trust::{
    AcquisitionContext, InMemorySeenVersions, MetadataKind, MinimumVersions, TrustError,
    TrustRootId,
};
use serde_json::{Map, Value, json};

use crate::fake_clock::FakeClock;
use crate::moving_clock::MovingClock;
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
use crate::trusted_root::{ROOT_EXPIRES_AT, RootRoles};

/// Runs `acquisition` with a context whose clock is fixed at `now`, no version seen and no
/// embedded minimum.
fn acquiring_at<T>(now: u64, acquisition: impl FnOnce(&AcquisitionContext<'_>) -> T) -> T {
    let clock = FakeClock::at(now);
    let seen_versions = InMemorySeenVersions::default();
    let context = AcquisitionContext::new(
        &clock,
        &seen_versions,
        TrustRootId::new("trusted-root".to_owned()),
        MinimumVersions::new(None, None),
    );
    acquisition(&context)
}

/// `members` with their `expires_at` replaced by `expires_at`.
fn expiring_at(mut members: Map<String, Value>, expires_at: u64) -> Map<String, Value> {
    members.insert("expires_at".to_owned(), json!(expires_at));
    members
}

#[test]
fn expired_root_metadata_is_refused() {
    let roles = RootRoles::seeded();
    let now = LIST_EXPIRES_AT - 1;
    let root = roles
        .trusted_root_expiring_at(now)
        .expect("verification checks no expiry, so the expired root metadata is trusted");
    let envelope = signed_by(
        &[&roles.publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        publishers_list_payload(&[ListedPublisher::acme()]),
    );
    let list = verify_list(&envelope, &root).expect("the publishers list is verified");

    let result = acquiring_at(now, |context| list.acquire(&root, context)).map(|_| "acquired");

    assert!(
        matches!(result, Err(TrustError::Expired(MetadataKind::Root))),
        "expected Expired(Root), got {result:?}"
    );
}

#[test]
fn expired_registry_index_is_refused() {
    let roles = RootRoles::seeded();
    let now = ROOT_EXPIRES_AT - 1;
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let envelope = signed_by(
        &[&roles.registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        expiring_at(
            registry_index_payload(
                PINNED_LIST_VERSION,
                PINNED_LIST_SHA256,
                &[ListedPack::new("weather-station", 3, 0xab, 40_960)],
            ),
            now,
        ),
    );
    let index =
        verify_index(&envelope, &root, &publishers_list).expect("the registry index is verified");

    let result = acquiring_at(now, |context| index.acquire(&root, context)).map(|_| "acquired");

    assert!(
        matches!(
            result,
            Err(TrustError::Expired(MetadataKind::RegistryIndex))
        ),
        "expected Expired(RegistryIndex), got {result:?}"
    );
}

#[test]
fn expired_publishers_list_is_refused() {
    let roles = RootRoles::seeded();
    let now = ROOT_EXPIRES_AT - 1;
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let envelope = signed_by(
        &[&roles.publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        expiring_at(publishers_list_payload(&[ListedPublisher::acme()]), now),
    );
    let list = verify_list(&envelope, &root).expect("the publishers list is verified");

    let result = acquiring_at(now, |context| list.acquire(&root, context)).map(|_| "acquired");

    assert!(
        matches!(
            result,
            Err(TrustError::Expired(MetadataKind::PublishersList))
        ),
        "expected Expired(PublishersList), got {result:?}"
    );
}

#[test]
fn expiry_is_judged_at_the_update_start_time() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let envelope = signed_by(
        &[&roles.publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        publishers_list_payload(&[ListedPublisher::acme()]),
    );
    let list = verify_list(&envelope, &root).expect("the publishers list is verified");
    // The root and the list both expire at `LIST_EXPIRES_AT`; the update begins one second before.
    let clock = MovingClock::at(LIST_EXPIRES_AT - 1);
    let no_version_seen = InMemorySeenVersions::default();
    let context = AcquisitionContext::new(
        &clock,
        &no_version_seen,
        TrustRootId::new("trusted-root".to_owned()),
        MinimumVersions::new(None, None),
    );
    clock.move_to(LIST_EXPIRES_AT + 1);

    let result = list.acquire(&root, &context).map(|_| "acquired");

    assert!(
        matches!(result, Ok("acquired")),
        "expected the publishers list to be acquired at the update start time, got {result:?}"
    );
}
