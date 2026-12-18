// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Embedded minimum versions": the build's minimums reach the gate through
//! `MinimumVersions`; the trusted root, the publishers list and the registry index expire one
//! second after `now` (design.md, G8).

use nolishido_trust::{
    AcquisitionContext, InMemorySeenVersions, MetadataKind, MinimumVersions, TrustError,
    TrustRootId, Version,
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
use crate::trusted_root::RootRoles;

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
        TrustRootId::new("trusted-root".to_owned()),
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
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is verified");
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
        TrustRootId::new("trusted-root".to_owned()),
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
