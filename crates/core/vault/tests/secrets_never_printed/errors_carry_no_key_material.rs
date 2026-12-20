// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Errors carry no key material" (vault, G26, G28, G30 S2): the keychain item of the
//! trust domain `app` is not a valid item document but holds a known test key, and the vault refuses
//! it with the typed corrupt-item error. One row per kind of corrupt document. The error's `Display`
//! and `Debug` must equal exactly those of `VaultError::CorruptKeychainItem`, which by itself
//! excludes the test key in hex, base64 or raw form (G28). The area's own keychain fake lives here,
//! so the area's `main.rs` gains one `mod` line (G30 S7).

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_vault::{
    AwsLcRandomBytes, BundleId, FileId, FilesExist, KeyProvider, KeychainError, KeychainStore,
    SecretDocument, TrustDomainId, Vault, VaultError,
};
use zeroize::Zeroizing;

const BUNDLE_ID: &str = "com.nolishido.shell";

const ACCOUNT: &str = "master-key.app";

/// The known test key carried by every corrupt document. Its bytes are not UTF-8, so the raw key
/// makes the non-UTF-8 row.
const TEST_KEY: [u8; 32] = [
    0xff, 0xfe, 0x00, 0x01, 0x7f, 0x80, 0xc3, 0x28, 0xa0, 0xa1, 0xe2, 0x28, 0xa1, 0xf0, 0x28, 0x8c,
    0xbc, 0x10, 0x32, 0x54, 0x76, 0x98, 0xba, 0xdc, 0xfe, 0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd,
];

/// In-memory `KeychainStore` fake whose only item is the app's master key item, standing in for
/// the OS keychain. It refuses every write, so a vault that missed the item and tried to create one
/// fails with a keychain error instead of a refusal of the item.
struct CorruptItemKeychain {
    secret: Vec<u8>,
}

impl KeychainStore for CorruptItemKeychain {
    fn read(&self, service: &str, account: &str) -> Result<Option<SecretDocument>, KeychainError> {
        let holds_item = service == BUNDLE_ID && account == ACCOUNT;
        Ok(holds_item.then(|| SecretDocument::new(Zeroizing::new(self.secret.clone()))))
    }

    fn write(
        &self,
        _service: &str,
        _account: &str,
        _document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        Err(KeychainError::Unavailable)
    }
}

/// Each corrupt keychain item document, named by what makes it corrupt.
fn corrupt_documents() -> Vec<(&'static str, Vec<u8>)> {
    let key = STANDARD.encode(TEST_KEY);
    let short_key = STANDARD.encode(&TEST_KEY[..31]);
    let mut non_utf8 = br#"{"v":1,"master_key":""#.to_vec();
    non_utf8.extend_from_slice(&TEST_KEY);
    non_utf8.extend_from_slice(br#"","files":{}}"#);
    vec![
        (
            "an unknown v",
            format!(r#"{{"v":2,"master_key":"{key}","files":{{}}}}"#).into_bytes(),
        ),
        (
            "a 31-byte key",
            format!(r#"{{"v":1,"master_key":"{short_key}","files":{{}}}}"#).into_bytes(),
        ),
        (
            "invalid base64",
            format!(r#"{{"v":1,"master_key":"*{key}","files":{{}}}}"#).into_bytes(),
        ),
        (
            "an unknown member",
            format!(r#"{{"v":1,"master_key":"{key}","files":{{}},"note":"x"}}"#).into_bytes(),
        ),
        (
            "malformed JSON",
            format!(r#"{{"v":1,"master_key":"{key}","files":{{}}"#).into_bytes(),
        ),
        ("non-UTF-8 bytes", non_utf8),
        (
            "a missing files",
            format!(r#"{{"v":1,"master_key":"{key}"}}"#).into_bytes(),
        ),
    ]
}

#[test]
fn errors_carry_no_key_material() {
    let corrupt_item = VaultError::CorruptKeychainItem;
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");

    for (row, document) in corrupt_documents() {
        let vault = Vault::new(
            BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
            Arc::new(CorruptItemKeychain { secret: document }),
            Arc::new(AwsLcRandomBytes),
        );

        let Err(error) = vault.file_key(&app, &settings, FilesExist::No) else {
            panic!(
                "row {row}: the vault must refuse the corrupt keychain item, but returned a key"
            );
        };

        assert_eq!(
            format!("{error}"),
            format!("{corrupt_item}"),
            "row {row}: the error's Display must equal the corrupt-item error's"
        );
        assert_eq!(
            format!("{error:?}"),
            format!("{corrupt_item:?}"),
            "row {row}: the error's Debug must equal the corrupt-item error's"
        );
    }
}
