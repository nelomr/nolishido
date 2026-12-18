// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Declared key ids match their keys" (publishers list).

use nolishido_trust::TrustError;

use crate::publishers_list_payload::{ListedPublisher, publishers_list_payload, verify_list};
use crate::signed_envelope::{PUBLISHERS_LIST_PAYLOAD_TYPE, signed_by};
use crate::signing_key::SigningKey;
use crate::signing_key_set::{SigningKeySet, THRESHOLD_ONE};
use crate::trusted_root::RootRoles;

#[test]
fn publishers_list_declaring_another_key_id_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    // The publisher's only key declares the key id of a key nothing else lists.
    let another_key_id = SigningKey::new(0xa3).declared_id().to_owned();
    let mismatched = ListedPublisher::with_keys(
        "acme",
        SigningKeySet::of_keys(
            vec![SigningKey::new(0xa1).declaring(another_key_id)],
            THRESHOLD_ONE,
        ),
        &["api.acme.example"],
    );
    let envelope = signed_by(
        &[&roles.publishers],
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        publishers_list_payload(&[mismatched]),
    );

    let result = verify_list(&envelope, &root).map(|_| "accepted");

    assert!(
        matches!(result, Err(TrustError::KeyIdMismatch)),
        "expected KeyIdMismatch, got {result:?}"
    );
}
