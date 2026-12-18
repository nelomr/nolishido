// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Publishers list".

use nolishido_trust::{MalformedReason, Role, TrustError};

use crate::publishers_list_payload::{ListedPublisher, publishers_list_payload, verify_list};
use crate::signed_envelope::{
    PUBLISHERS_LIST_PAYLOAD_TYPE, REGISTRY_INDEX_PAYLOAD_TYPE, signed_by,
};
use crate::signing_key_set::{THRESHOLD_ONE, THRESHOLD_TWO};
use crate::trusted_root::RootRoles;

#[test]
fn publishers_list_signed_by_the_publishers_role_is_accepted() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers = [ListedPublisher::acme(), ListedPublisher::globex()];
    let envelope = signed_by(
        &[&roles.publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        publishers_list_payload(&publishers),
    );

    let result = verify_list(&envelope, &root);

    let list = result.expect("a publishers list signed by its publishers keys is accepted");
    for publisher in &publishers {
        let listed = list
            .require_publisher(&publisher.id())
            .expect("every publisher of the list is available");
        assert!(
            listed.id() == &publisher.id(),
            "expected the publisher looked up"
        );
        assert!(
            listed.keys() == &publisher.role_keys(),
            "expected the listed keys and threshold of the publisher"
        );
        assert_eq!(listed.api_hosts(), publisher.api_hosts().as_slice());
    }
}

#[test]
fn publishers_list_signed_by_another_role_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let envelope = signed_by(
        &[&roles.registry],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        publishers_list_payload(&[ListedPublisher::acme()]),
    );

    let result = verify_list(&envelope, &root).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
}

#[test]
fn publishers_list_against_a_root_without_the_publishers_role_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles
        .trusted_root_without(Role::Publishers)
        .expect("the root metadata is trusted");
    let envelope = signed_by(
        &[&roles.publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        publishers_list_payload(&[ListedPublisher::acme()]),
    );

    let result = verify_list(&envelope, &root).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::RoleNotListed(Role::Publishers))),
        "expected RoleNotListed(Publishers), got {result:?}"
    );
}

#[test]
fn publishers_list_with_another_payload_type_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let envelope = signed_by(
        &[&roles.publishers],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        publishers_list_payload(&[ListedPublisher::acme()]),
    );

    let result = verify_list(&envelope, &root).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::WrongPayloadType)),
        "expected WrongPayloadType, got {result:?}"
    );
}

#[test]
fn publishers_list_repeating_a_publisher_id_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let mirror = ListedPublisher::new("acme", &[0xc1], THRESHOLD_ONE, &["mirror.acme.example"]);
    let envelope = signed_by(
        &[&roles.publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        publishers_list_payload(&[ListedPublisher::acme(), mirror]),
    );

    let result = verify_list(&envelope, &root).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::Malformed(MalformedReason::Shape))),
        "expected Malformed(Shape), got {result:?}"
    );
}

#[test]
fn publisher_with_fewer_keys_than_its_threshold_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    // One key id listed twice: two keys, one distinct key id, threshold 2.
    let unreachable =
        ListedPublisher::new("acme", &[0xa1, 0xa1], THRESHOLD_TWO, &["api.acme.example"]);
    let envelope = signed_by(
        &[&roles.publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        publishers_list_payload(&[unreachable]),
    );

    let result = verify_list(&envelope, &root).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::RoleThresholdUnreachable)),
        "expected RoleThresholdUnreachable, got {result:?}"
    );
}
