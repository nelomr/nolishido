// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "File key and keychain secret print REDACTED" (vault, G27 item 3, G28): `Debug` and
//! `Display` of a file key and of a keychain item secret are exactly `[REDACTED]`. The exact
//! equality by itself excludes the test bytes in any form (raw, hex, base64), as none of them fits
//! in `[REDACTED]`.

use nolishido_vault::{FileKey, SecretDocument};
use zeroize::Zeroizing;

const FILE_KEY_BYTES: [u8; 32] = *b"file key test bytes 0123456789AB";

const KEYCHAIN_SECRET_BYTES: &[u8] = b"keychain item secret: known test bytes 7f3a";

const REDACTED: &str = "[REDACTED]";

#[test]
fn file_key_and_keychain_secret_print_redacted() {
    let file_key = FileKey::new(Zeroizing::new(FILE_KEY_BYTES));
    let keychain_secret = SecretDocument::new(Zeroizing::new(KEYCHAIN_SECRET_BYTES.to_vec()));

    assert_eq!(
        format!("{file_key:?}"),
        REDACTED,
        "FileKey Debug must print exactly {REDACTED}"
    );
    assert_eq!(
        format!("{file_key}"),
        REDACTED,
        "FileKey Display must print exactly {REDACTED}"
    );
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
