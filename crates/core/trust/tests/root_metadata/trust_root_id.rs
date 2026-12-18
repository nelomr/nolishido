// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Trust root id" (one key, several keys in either order, the same keys with another
//! threshold) and requirement "Trust root id read as text" (fingerprint text that is not 64
//! lowercase hex characters).

use nolishido_trust::{TrustError, TrustRootId, TrustRootIdError};

use crate::computed_root_id::computed_root_id;
use crate::root_payload::{
    PrimaryRoles, ROOT_PAYLOAD_TYPE, RootRole, THRESHOLD_ONE, THRESHOLD_TWO, verify,
};
use crate::signing_key::SigningKey;

/// The trust root id of the primary root metadata whose `root` role is `root`, once verified.
fn verified_id(root: RootRole) -> Result<TrustRootId, TrustError> {
    let mut roles = PrimaryRoles::primary();
    roles.root = root;
    verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload())).map(|root| root.id().clone())
}

#[test]
fn root_with_one_root_key_takes_its_key_id() {
    let key_id = SigningKey::new(0x11).declared_id().to_owned();

    let id = verified_id(RootRole::new(&[0x11], THRESHOLD_ONE))
        .expect("root metadata signed by its one root key is trusted");

    assert_eq!(id.as_str(), key_id);
}

#[test]
fn root_with_several_root_keys_takes_the_id_of_its_key_set() {
    let key_id_a = SigningKey::new(0x11).declared_id().to_owned();
    let key_id_b = SigningKey::new(0x12).declared_id().to_owned();

    let a_then_b = verified_id(RootRole::new(&[0x11, 0x12], THRESHOLD_ONE))
        .expect("root metadata listing A then B is trusted");
    let b_then_a = verified_id(RootRole::new(&[0x12, 0x11], THRESHOLD_ONE))
        .expect("root metadata listing B then A is trusted");

    assert_eq!(a_then_b, b_then_a);
    assert_ne!(a_then_b.as_str(), key_id_a);
    assert_ne!(a_then_b.as_str(), key_id_b);
    assert_eq!(
        a_then_b.as_str(),
        computed_root_id(&[&key_id_a, &key_id_b], THRESHOLD_ONE)
    );
}

#[test]
fn same_root_keys_with_another_threshold_take_another_trust_root_id() {
    let threshold_two = verified_id(RootRole::new(&[0x11, 0x12], THRESHOLD_TWO))
        .expect("root metadata of keys A and B with threshold 2 is trusted");
    let threshold_one = verified_id(RootRole::new(&[0x11, 0x12], THRESHOLD_ONE))
        .expect("root metadata of keys A and B with threshold 1 is trusted");

    assert_ne!(threshold_two, threshold_one);
}

#[test]
fn fingerprint_text_that_is_not_64_lowercase_hex_characters_is_refused() {
    let id = verified_id(RootRole::new(&[0x11, 0x12], THRESHOLD_TWO))
        .expect("root metadata of keys A and B is trusted");
    let upper_case = id.as_str().to_ascii_uppercase();
    assert_ne!(upper_case, id.as_str(), "the id holds hex letters");
    let other_length: String = id.as_str().chars().skip(1).collect();

    let read_upper_case = TrustRootId::parse(&upper_case);
    let read_other_length = TrustRootId::parse(&other_length);
    let read_lowercase = TrustRootId::parse(id.as_str());

    assert!(
        matches!(read_upper_case, Err(TrustRootIdError::MalformedTrustRootId)),
        "expected MalformedTrustRootId for upper-case hex, got {read_upper_case:?}"
    );
    assert!(
        matches!(
            read_other_length,
            Err(TrustRootIdError::MalformedTrustRootId)
        ),
        "expected MalformedTrustRootId for 63 characters, got {read_other_length:?}"
    );
    assert_eq!(read_lowercase.ok(), Some(id));
}
