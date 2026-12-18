// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Acquired registry index keeps its pin" (R12): a registry index that pinned the
//! acquired publishers list version 7 passes the gate one second before the trusted root and the
//! index expire, with no version seen and no embedded minimum (G8), and is paired with that list
//! and with another acquired list of the same version, whose payload bytes differ.

use nolishido_trust::{
    AcquisitionContext, AwsLcSha256, InMemorySeenVersions, MinimumVersions, TrustError, TrustRootId,
};

use crate::fake_clock::FakeClock;
use crate::publishers_list_payload::{ListedPublisher, acquired_list, publishers_list_payload};
use crate::registry_index_payload::{
    ListedPack, PINNED_LIST_SHA256, PINNED_LIST_VERSION, pinned_publishers_list,
    registry_index_payload, verify_index,
};
use crate::signed_envelope::{
    PUBLISHERS_LIST_PAYLOAD_TYPE, REGISTRY_INDEX_PAYLOAD_TYPE, signed_by,
};
use crate::trusted_root::{ROOT_EXPIRES_AT, RootRoles};

#[test]
fn acquired_registry_index_paired_with_another_publishers_list_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let pinned_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    // Version 7 as well, listing `acme`, so only its payload bytes tell it from the pinned list.
    let other_list = acquired_list(
        &signed_by(
            &[&roles.publishers],
            PUBLISHERS_LIST_PAYLOAD_TYPE,
            publishers_list_payload(&[ListedPublisher::acme()]),
        ),
        &root,
    )
    .expect("the other publishers list is acquired");
    let envelope = signed_by(
        &[&roles.registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        registry_index_payload(
            PINNED_LIST_VERSION,
            PINNED_LIST_SHA256,
            &[ListedPack::new("weather-station", 3, 0xab, 40_960)],
        ),
    );
    let index =
        verify_index(&envelope, &root, &pinned_list).expect("the registry index is verified");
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

    let with_pinned = acquired.require_pinned_list(&pinned_list, &AwsLcSha256);
    let with_other = acquired.require_pinned_list(&other_list, &AwsLcSha256);

    assert!(
        matches!(with_pinned, Ok(())),
        "expected the pinned publishers list to pass the check, got {with_pinned:?}"
    );
    assert!(
        matches!(with_other, Err(TrustError::PinMismatch)),
        "expected PinMismatch for the other publishers list, got {with_other:?}"
    );
}
