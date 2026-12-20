// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Deriving a file key writes nothing to the keychain" (vault, Q7): with the keychain item
//! of the trust domain `app` already seeded with a known master key (G42 items 2 and 3), file key
//! requests for `settings`, `monitors` and `audit` make no keychain write, leave the seeded item as
//! the only item and leave its stored secret byte-equal to the seed.

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use nolishido_vault::{
    AwsLcRandomBytes, BundleId, FileId, FilesExist, KeyProvider, TrustDomainId, Vault,
};
use zeroize::Zeroizing;

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

const ACCOUNT: &str = "master-key.app";

/// The known test master key: the bytes 0x00 to 0x1f.
const MASTER_KEY: [u8; 32] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
];

#[test]
fn deriving_a_file_key_writes_nothing_to_the_keychain() {
    let item = Zeroizing::new(
        format!(
            r#"{{"v":1,"master_key":"{}","files":{{}}}}"#,
            STANDARD.encode(MASTER_KEY)
        )
        .into_bytes(),
    );
    let keychain = Arc::new(MemoryKeychain::seeded(BUNDLE_ID, ACCOUNT, item.clone()));
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        keychain.clone(),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");

    for file in ["settings", "monitors", "audit"] {
        let file_id = FileId::new(file.to_owned()).expect("the file id is valid");
        vault
            .file_key(&app, &file_id, FilesExist::No)
            .expect("the vault derives the file key from the seeded master key");
    }

    assert_eq!(
        keychain.write_count(),
        0,
        "deriving file keys must not create or rewrite any keychain item"
    );
    assert_eq!(
        keychain.item_names(),
        vec![(BUNDLE_ID.to_owned(), ACCOUNT.to_owned())],
        "the keychain must hold no item other than the trust domain's seeded one"
    );
    let stored = keychain
        .secret(BUNDLE_ID, ACCOUNT)
        .expect("the trust domain's item still exists");
    // Compared without `assert_eq!` so a failure never prints secret bytes.
    assert!(
        *stored == *item,
        "the trust domain's item must still hold the seeded secret"
    );
}
