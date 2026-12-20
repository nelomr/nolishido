// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Master key prints REDACTED" (vault, G26, G30 S4): `Debug` and `Display` of a master
//! key are exactly `[REDACTED]`. The exact equality by itself excludes the test bytes in any form
//! (raw, hex, base64), as none of them fits in `[REDACTED]` (G27 item 3, G28).

use zeroize::Zeroizing;

const MASTER_KEY_BYTES: [u8; 32] = *b"master key test bytes 0123456789";

const REDACTED: &str = "[REDACTED]";

#[test]
fn master_key_prints_redacted() {
    let key = super::MasterKey::new(Zeroizing::new(MASTER_KEY_BYTES));

    assert_eq!(
        format!("{key:?}"),
        REDACTED,
        "MasterKey Debug must print exactly {REDACTED}"
    );
    assert_eq!(
        format!("{key}"),
        REDACTED,
        "MasterKey Display must print exactly {REDACTED}"
    );
}
