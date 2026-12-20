// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "File key matches the HKDF-SHA256 derivation" (vault, Q7): with a known master key
//! seeded in the keychain item of the trust domain `app` (G30 H1), the vault's file key of the file
//! id `settings` equals HKDF-SHA256 (RFC 5869) of that master key with an empty salt and the info
//! `nolishido-store-file-key/v1/app/settings`, 32 bytes. The expected key is computed here from
//! HMAC-SHA256 written out, independently of the vault's HKDF adapter and of `aws-lc-rs` `hkdf`.
//! The key is compared through the public `FileKey::expose_hex` (G38).

use std::fmt::Write as _;
use std::sync::Arc;

use aws_lc_rs::hmac;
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

const INFO: &[u8] = b"nolishido-store-file-key/v1/app/settings";

/// HKDF-SHA256 (RFC 5869 section 2) of `ikm` with an empty salt and `info`, 32 bytes long, written
/// out with HMAC-SHA256.
fn hkdf_sha256(ikm: &[u8], info: &[u8]) -> hmac::Tag {
    // RFC 5869 section 2.2: a salt that is not provided is a string of HashLen (32) zero bytes.
    let salt = hmac::Key::new(hmac::HMAC_SHA256, &[0_u8; 32]);
    // Extract (section 2.2): PRK = HMAC-Hash(salt, IKM).
    let prk = hmac::sign(&salt, ikm);
    // Expand (section 2.3): T(1) = HMAC-Hash(PRK, info | 0x01); L = 32 = HashLen, so OKM = T(1).
    let mut expand = hmac::Context::with_key(&hmac::Key::new(hmac::HMAC_SHA256, prk.as_ref()));
    expand.update(info);
    expand.update(&[0x01]);
    expand.sign()
}

#[test]
fn file_key_matches_the_hkdf_sha256_derivation() {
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

    // `FilesExist::No`: the item exists, and only `Yes` with no item is ever refused.
    let file_key = vault
        .file_key(&app, &settings, FilesExist::No)
        .expect("the vault derives the file key from the seeded master key");

    let mut expected = String::with_capacity(64);
    for byte in hkdf_sha256(&MASTER_KEY, INFO).as_ref() {
        write!(expected, "{byte:02x}").expect("writing to a String cannot fail");
    }
    // Compared without `assert_eq!` so a failure never prints key bytes.
    assert!(
        *file_key.expose_hex() == expected,
        "the file key must equal HKDF-SHA256 of the master key with an empty salt and the info \
         nolishido-store-file-key/v1/app/settings"
    );
}
