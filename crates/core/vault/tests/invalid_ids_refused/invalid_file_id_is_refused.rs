// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Invalid file id is refused" (vault, G17): `1settings`, `settings.db` and a 33-character
//! name of lowercase letters are refused with the invalid-id error. A 32-character name of lowercase
//! letters, the longest the pattern `^[a-z][a-z0-9-]{0,31}$` allows, is accepted, so the refusals come
//! from the pattern and the 33-character refusal from its length bound.

use nolishido_vault::{FileId, VaultError};

#[test]
fn invalid_file_id_is_refused() {
    let thirty_three_letters = "a".repeat(33);
    for invalid in ["1settings", "settings.db", thirty_three_letters.as_str()] {
        let built = FileId::new(invalid.to_owned());
        assert!(
            matches!(built, Err(VaultError::InvalidId)),
            "file id {invalid:?} must be refused with the invalid-id error, got {built:?}"
        );
    }

    let thirty_two_letters = "a".repeat(32);
    let valid = FileId::new(thirty_two_letters.clone());
    assert!(
        valid.is_ok(),
        "file id {thirty_two_letters:?} (32 lowercase letters) must be accepted, got {valid:?}"
    );
}
