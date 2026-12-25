// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Invalid name of a signing key is refused" (vault): `First`, `first.key`, `first:key`, an
//! empty text and a 33-character name of lowercase letters are refused with the invalid-id error.
//! `first` and a name of 32 lowercase letters, the longest the pattern `^[a-z][a-z0-9-]{0,31}$` allows,
//! are accepted and keep their text, which names the keychain account.

use nolishido_vault::{SigningKeyName, VaultError};

#[test]
fn invalid_name_of_a_signing_key_is_refused() {
    let thirty_three_letters = "a".repeat(33);
    for invalid in [
        "First",
        "first.key",
        "first:key",
        "",
        thirty_three_letters.as_str(),
    ] {
        let built = SigningKeyName::new(invalid.to_owned());
        assert!(
            matches!(built, Err(VaultError::InvalidId)),
            "the name {invalid:?} must be refused with the invalid-id error, got {built:?}"
        );
    }

    let thirty_two_letters = "a".repeat(32);
    for valid in ["first", thirty_two_letters.as_str()] {
        let built = SigningKeyName::new(valid.to_owned());
        assert!(
            matches!(&built, Ok(name) if name.as_str() == valid),
            "the name {valid:?} must be accepted and keep its text, got {built:?}"
        );
    }
}
