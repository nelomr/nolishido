// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Reserved trust domain id is refused" (vault, G45): a trust domain id names the store's
//! subdirectory for that trust domain, so the Windows reserved device names `con`, `prn`, `aux`, `nul`,
//! `com1` to `com9` and `lpt1` to `lpt9` are refused with the invalid-id error on every OS.

use nolishido_vault::{TrustDomainId, VaultError};

#[test]
fn reserved_trust_domain_id_is_refused() {
    let numbered = ["com", "lpt"]
        .into_iter()
        .flat_map(|prefix| (1..=9).map(move |digit| format!("{prefix}{digit}")));
    let reserved = ["con", "prn", "aux", "nul"]
        .into_iter()
        .map(str::to_owned)
        .chain(numbered);

    for name in reserved {
        let built = TrustDomainId::new(name.clone());
        assert!(
            matches!(built, Err(VaultError::InvalidId)),
            "trust domain id {name:?} must be refused with the invalid-id error, got {built:?}"
        );
    }
}
