// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Invalid bundle id is refused" (vault, G17): `nolishido`, `Com.nolishido.shell` and
//! `com..nolishido` are refused with the invalid-id error. `com.nolishido.shell` is accepted and keeps
//! its text, the keychain service name, so the refusals come from the pattern and not from a
//! constructor that refuses everything.

use nolishido_vault::{BundleId, VaultError};

#[test]
fn invalid_bundle_id_is_refused() {
    for invalid in ["nolishido", "Com.nolishido.shell", "com..nolishido"] {
        let built = BundleId::new(invalid.to_owned());
        assert!(
            matches!(built, Err(VaultError::InvalidId)),
            "bundle id {invalid:?} must be refused with the invalid-id error, got {built:?}"
        );
    }

    let valid = BundleId::new("com.nolishido.shell".to_owned())
        .expect("bundle id \"com.nolishido.shell\" must be accepted");
    assert_eq!(valid.as_str(), "com.nolishido.shell");
}
