// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Size of trust metadata is limited", its publishers list and registry index
//! scenarios: correctly signed envelopes brought to an exact size by spaces after their JSON.

use nolishido_trust::{TrustError, VerifiedRoot};

use crate::publishers_list_payload::{ListedPublisher, publishers_list_payload, verify_list};
use crate::registry_index_payload::{
    ListedPack, PINNED_LIST_SHA256, PINNED_LIST_VERSION, pinned_publishers_list,
    registry_index_payload, verify_index,
};
use crate::signed_envelope::{
    PUBLISHERS_LIST_PAYLOAD_TYPE, REGISTRY_INDEX_PAYLOAD_TYPE, signed_by,
};
use crate::trusted_root::RootRoles;

/// The most bytes that the envelope of a publishers list or of a registry index may have.
const LIMIT: usize = 8_388_608;

/// `envelope` followed by the spaces that bring it to `length` bytes.
fn with_spaces_to(length: usize, envelope: String) -> String {
    let spaces = " ".repeat(length - envelope.len());
    envelope + &spaces
}

/// A publishers list signed by a threshold of the `publishers` keys of `roles`, whose envelope has
/// `length` bytes, verified against `root`.
fn verify_list_of(length: usize, roles: &RootRoles, root: &VerifiedRoot) -> Result<(), TrustError> {
    let envelope = signed_by(
        &[&roles.publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        publishers_list_payload(&[ListedPublisher::acme()]),
    );
    verify_list(&with_spaces_to(length, envelope), root).map(drop)
}

/// A registry index signed by a threshold of the `registry` keys of `roles`, whose envelope has
/// `length` bytes, verified against `root` and the acquired publishers list that it pins.
fn verify_index_of(
    length: usize,
    roles: &RootRoles,
    root: &VerifiedRoot,
) -> Result<(), TrustError> {
    let publishers_list = pinned_publishers_list(roles, root)?;
    let envelope = signed_by(
        &[&roles.registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        registry_index_payload(
            PINNED_LIST_VERSION,
            PINNED_LIST_SHA256,
            &[ListedPack::new("weather-station", 3, 0xab, 40_960)],
        ),
    );
    verify_index(&with_spaces_to(length, envelope), root, &publishers_list).map(drop)
}

#[test]
fn publishers_list_or_registry_index_over_the_limit_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");

    let results = [
        verify_list_of(LIMIT + 1, &roles, &root),
        verify_index_of(LIMIT + 1, &roles, &root),
    ];

    assert_eq!(
        results.map(|result| result.map_err(|error| error.code())),
        [
            Err("Oversized.PublishersList"),
            Err("Oversized.RegistryIndex")
        ]
    );
}

#[test]
fn publishers_list_and_registry_index_at_the_limit_are_accepted() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");

    let results = [
        verify_list_of(LIMIT, &roles, &root),
        verify_index_of(LIMIT, &roles, &root),
    ];

    assert_eq!(
        results.map(|result| result.map_err(|error| error.code())),
        [Ok(()), Ok(())]
    );
}

#[test]
fn size_is_judged_before_anything_else() {
    let root = RootRoles::seeded()
        .trusted_root()
        .expect("the root metadata is trusted");
    let not_an_envelope = "x".repeat(LIMIT + 1);

    let result = verify_list(&not_an_envelope, &root).map(drop);

    assert_eq!(
        result.map_err(|error| error.code()),
        Err("Oversized.PublishersList")
    );
}
