// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Signature of a list or an index comes before its content": documents that break
//! two rules, refused for the one that is judged first.

use nolishido_trust::{Role, TrustError};

use crate::publishers_list_payload::{ListedPublisher, publishers_list_payload, verify_list};
use crate::registry_index_payload::{pinned_publishers_list, verify_index};
use crate::signed_envelope::{
    PUBLISHERS_LIST_PAYLOAD_TYPE, REGISTRY_INDEX_PAYLOAD_TYPE, signed_by, signed_text_by,
};
use crate::trusted_root::RootRoles;

/// The content of neither a publishers list nor a registry index.
const MALFORMED_CONTENT: &str = "not a JSON object";

#[test]
fn malformed_publishers_list_with_a_bad_signature_is_refused_for_its_signature() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let envelope = signed_text_by(
        &[&roles.registry],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        MALFORMED_CONTENT,
    );

    let result = verify_list(&envelope, &root).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
}

#[test]
fn malformed_registry_index_with_a_bad_signature_is_refused_for_its_signature() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let envelope = signed_text_by(
        &[&roles.publishers],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        MALFORMED_CONTENT,
    );

    let result = verify_index(&envelope, &root, &publishers_list).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
}

#[test]
fn document_of_another_type_with_a_bad_signature_is_refused_for_its_signature() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let envelope = signed_by(
        &[&roles.registry],
        REGISTRY_INDEX_PAYLOAD_TYPE,
        publishers_list_payload(&[ListedPublisher::acme()]),
    );

    let result = verify_list(&envelope, &root).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
}

#[test]
fn role_that_is_not_delegated_comes_before_the_envelope() {
    let root = RootRoles::seeded()
        .trusted_root_without(Role::Publishers)
        .expect("the root metadata is trusted");

    let result = verify_list("not an envelope", &root).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::RoleNotListed(Role::Publishers))),
        "expected RoleNotListed(Publishers), got {result:?}"
    );
}
