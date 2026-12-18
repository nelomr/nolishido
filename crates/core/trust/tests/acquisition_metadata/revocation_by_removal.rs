// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Revocation by removal", its publishers-list lookup half in the verified and the
//! acquired list (R7; the pack half is proven at install, tasks.md 8.4).

use nolishido_trust::TrustError;

use crate::publishers_list_payload::{
    ListedPublisher, acquired_list, publishers_list_payload, verify_list,
};
use crate::signed_envelope::{PUBLISHERS_LIST_PAYLOAD_TYPE, signed_by};
use crate::trusted_root::RootRoles;

#[test]
fn pack_of_a_removed_publisher_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let removed = ListedPublisher::acme();
    // The list after `acme` was removed: only `globex` remains.
    let envelope = signed_by(
        &[&roles.publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        publishers_list_payload(&[ListedPublisher::globex()]),
    );
    let list = verify_list(&envelope, &root).expect("the publishers list without acme is verified");

    let result = list.require_publisher(&removed.id()).map(|_| "listed");

    assert!(
        matches!(result, Err(TrustError::PublisherNotListed)),
        "expected PublisherNotListed, got {result:?}"
    );
}

#[test]
fn acquired_publishers_list_looks_up_its_publishers() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let listed = ListedPublisher::acme();
    let unlisted = ListedPublisher::globex();
    let envelope = signed_by(
        &[&roles.publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        publishers_list_payload(&[ListedPublisher::acme()]),
    );
    let list = acquired_list(&envelope, &root).expect("the publishers list is acquired");

    let found = list.require_publisher(&listed.id());
    let not_found = list.require_publisher(&unlisted.id()).map(|_| "listed");

    let found = found.expect("the listed publisher is found");
    assert!(
        found.id() == &listed.id(),
        "expected the publisher looked up"
    );
    assert!(
        found.keys() == &listed.role_keys(),
        "expected the listed keys and threshold of the publisher"
    );
    assert_eq!(found.api_hosts(), listed.api_hosts().as_slice());
    assert!(
        matches!(not_found, Err(TrustError::PublisherNotListed)),
        "expected PublisherNotListed, got {not_found:?}"
    );
}
