// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Edge test of task 5.3: an item written through `OsKeychain` under a per-run bundle id reads back
//! with the same bytes, and after it is deleted the keychain reports no item. The adapter has no
//! delete, so the item is deleted through the keyring-core entry, as the spike did.

use keyring_core::Entry;
use nolishido_vault::{KeychainStore, OsKeychain, SecretDocument};
use zeroize::Zeroizing;

use crate::delete_on_drop::DeleteOnDrop;
use crate::github_runner::{assert_github_hosted_runner, per_run_bundle_id};
use crate::os_store::os_store;

const ACCOUNT: &str = "os-keychain-edge-test";

// A dummy document of the item's shape (standard base64 of 32 zero bytes), never a real key.
const DOCUMENT: &[u8] =
    br#"{"v":1,"master_key":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=","files":{}}"#;

#[test]
fn write_read_back_and_delete() {
    assert_github_hosted_runner();
    let service = per_run_bundle_id("write-read-back-and-delete")
        .expect("GitHub Actions sets the run id and attempt");
    let store = os_store().expect("the OS credential store opens");
    let item = DeleteOnDrop(
        Entry::new_in_store(&store, &service, ACCOUNT).expect("the entry specifier is valid"),
    );
    let keychain = OsKeychain::new();

    let written = keychain.write(
        &service,
        ACCOUNT,
        &SecretDocument::new(Zeroizing::new(DOCUMENT.to_vec())),
    );
    assert!(written.is_ok(), "the item is written to the OS keychain");

    let read_back = keychain.read(&service, ACCOUNT);
    assert!(
        matches!(&read_back, Ok(Some(document)) if document.bytes() == DOCUMENT),
        "the item reads back with the bytes that were written"
    );

    assert!(
        item.0.delete_credential().is_ok(),
        "the item is deleted from the OS keychain"
    );
    assert!(
        matches!(keychain.read(&service, ACCOUNT), Ok(None)),
        "a deleted item reads back as no item"
    );
}
