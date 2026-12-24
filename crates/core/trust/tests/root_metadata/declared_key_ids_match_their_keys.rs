// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Declared key ids match their keys" (root metadata).

use nolishido_trust::TrustError;

use crate::root_payload::{PrimaryRoles, ROOT_PAYLOAD_TYPE, RootRole, THRESHOLD_TWO, verify};
use crate::signing_key::SigningKey;

#[test]
fn root_metadata_declaring_another_key_id_is_refused() {
    let mut roles = PrimaryRoles::primary();
    // The first `root` key, one of the threshold signers, declares the key id of a key no role
    // lists, in the listing and in its signature entries.
    let another_key_id = SigningKey::new(0x14).declared_id().to_owned();
    roles.root = RootRole::of_keys(
        vec![
            SigningKey::new(0x11).declaring(another_key_id),
            SigningKey::new(0x12),
            SigningKey::new(0x13),
        ],
        THRESHOLD_TWO,
    );

    let result =
        verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload())).map(|_| "trusted");

    assert!(
        matches!(result, Err(TrustError::KeyIdMismatch)),
        "expected KeyIdMismatch, got {result:?}"
    );
}

#[test]
fn delegated_role_key_declaring_another_key_id_is_refused() {
    let mut roles = PrimaryRoles::primary();
    // One key listed twice, the second time under the key id of a key no role lists: its holder
    // alone would meet the threshold of two.
    let another_key_id = SigningKey::new(0x14).declared_id().to_owned();
    roles.publishers = RootRole::of_keys(
        vec![
            SigningKey::new(0x21),
            SigningKey::new(0x21).declaring(another_key_id),
        ],
        THRESHOLD_TWO,
    );

    let result =
        verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload())).map(|_| "trusted");

    assert!(
        matches!(result, Err(TrustError::KeyIdMismatch)),
        "expected KeyIdMismatch, got {result:?}"
    );
}
