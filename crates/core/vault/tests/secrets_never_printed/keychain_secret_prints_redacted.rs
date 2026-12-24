// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "File key and keychain secret print REDACTED" (vault), its keychain secret: `Debug` and
//! `Display` of a keychain item secret are exactly `[REDACTED]`. The exact equality by itself
//! excludes the test bytes in any form (raw, hex, base64), as none of them fits in `[REDACTED]`.

use nolishido_vault::SecretDocument;
use zeroize::Zeroizing;

const KEYCHAIN_SECRET_BYTES: &[u8] = b"keychain item secret: known test bytes 7f3a";

const REDACTED: &str = "[REDACTED]";

#[test]
fn keychain_secret_prints_redacted() {
    let keychain_secret = SecretDocument::new(Zeroizing::new(KEYCHAIN_SECRET_BYTES.to_vec()));

    assert_eq!(
        format!("{keychain_secret:?}"),
        REDACTED,
        "SecretDocument Debug must print exactly {REDACTED}"
    );
    assert_eq!(
        format!("{keychain_secret}"),
        REDACTED,
        "SecretDocument Display must print exactly {REDACTED}"
    );
}
