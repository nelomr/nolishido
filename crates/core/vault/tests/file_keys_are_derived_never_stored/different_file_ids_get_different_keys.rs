// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Different file ids get different keys" (vault, Q7): with a known master key seeded in
//! the keychain item of the trust domain `app` (G42 item 3), the vault's file keys of the file ids
//! `settings` and `monitors` differ. The keys are compared through the public
//! `FileKey::expose_hex` (G38), never with `assert_ne!`, so a failure prints no key.

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_vault::{
    AwsLcRandomBytes, BundleId, FileId, FilesExist, KeyProvider, TrustDomainId, Vault,
};
use zeroize::Zeroizing;

use crate::seeded_keychain::SeededKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

const ACCOUNT: &str = "master-key.app";

/// The known test master key: the bytes 0x00 to 0x1f.
const MASTER_KEY: [u8; 32] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
];

#[test]
fn different_file_ids_get_different_keys() {
    let item = format!(
        r#"{{"v":1,"master_key":"{}","files":{{}}}}"#,
        STANDARD.encode(MASTER_KEY)
    );
    let keychain = Arc::new(SeededKeychain::new(
        BUNDLE_ID,
        ACCOUNT,
        Zeroizing::new(item.into_bytes()),
    ));
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        keychain,
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");
    let monitors = FileId::new("monitors".to_owned()).expect("the file id is valid");

    let settings_key = vault
        .file_key(&app, &settings, FilesExist::No)
        .expect("the vault derives the file key of settings from the seeded master key");
    let monitors_key = vault
        .file_key(&app, &monitors, FilesExist::No)
        .expect("the vault derives the file key of monitors from the seeded master key");

    // Compared without `assert_ne!` so a failure never prints key bytes.
    assert!(
        *settings_key.expose_hex() != *monitors_key.expose_hex(),
        "the file keys of settings and monitors in the same trust domain must differ"
    );
}
