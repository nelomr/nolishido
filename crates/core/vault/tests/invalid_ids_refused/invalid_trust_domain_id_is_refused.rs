// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Invalid trust domain id is refused" (vault, G17): `App`, `../app` and an empty text are
//! refused with the invalid-id error. The app's own trust domain id `app` (design.md "Vault") and
//! `app2`, a digit after the leading letter as `^[a-z][a-z0-9-]{0,31}$` allows, are accepted, so the
//! refusals come from the pattern and not from a constructor that refuses everything.

use nolishido_vault::{TrustDomainId, VaultError};

#[test]
fn invalid_trust_domain_id_is_refused() {
    for invalid in ["App", "../app", ""] {
        let built = TrustDomainId::new(invalid.to_owned());
        assert!(
            matches!(built, Err(VaultError::InvalidId)),
            "trust domain id {invalid:?} must be refused with the invalid-id error, got {built:?}"
        );
    }

    for valid in ["app", "app2"] {
        let built = TrustDomainId::new(valid.to_owned());
        assert!(
            built.is_ok(),
            "trust domain id {valid:?} must be accepted, got {built:?}"
        );
    }
}
