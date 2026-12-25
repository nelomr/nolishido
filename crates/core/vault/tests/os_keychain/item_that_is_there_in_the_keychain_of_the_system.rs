// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Item that is there in the keychain of the system" (vault): `OsKeychain` gives the bytes of an
//! item written as version 0.5.0 writes it, refuses to add another with its name and gives the same bytes
//! again. Asked then to write over it, it gives the new bytes.

use nolishido_vault::{KeychainError, KeychainStore, OsKeychain, SecretDocument};
use zeroize::Zeroizing;

use crate::delete_on_drop::DeleteOnDrop;
use crate::github_runner::{assert_github_hosted_runner, per_run_bundle_id};
use crate::item_of_version_0_5_0::write_item_of_0_5_0;
use crate::os_store::OsItem;

const ACCOUNT: &str = "master-key.app";

// Dummy documents of the item's shape (standard base64 of 32 zero bytes), never a real key.
const WRITTEN: &[u8] =
    br#"{"v":1,"master_key":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=","files":{}}"#;

const NEW: &[u8] =
    br#"{"v":1,"master_key":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=","files":{"settings":1}}"#;

#[test]
fn item_that_is_there_in_the_keychain_of_the_system() {
    assert_github_hosted_runner();
    let service = per_run_bundle_id("item-that-is-there")
        .expect("GitHub Actions sets the run id and attempt");
    let _item =
        DeleteOnDrop(OsItem::new(&service, ACCOUNT).expect("the OS credential store opens"));
    write_item_of_0_5_0(&service, ACCOUNT, WRITTEN).expect("the item is written");
    let keychain = OsKeychain::new();
    let new = SecretDocument::new(Zeroizing::new(NEW.to_vec()));

    let read = keychain.read(&service, ACCOUNT);
    let added = keychain.add(&service, ACCOUNT, &new);
    let read_again = keychain.read(&service, ACCOUNT);
    let written_over = keychain.write(&service, ACCOUNT, &new);
    let read_at_last = keychain.read(&service, ACCOUNT);

    assert!(
        matches!(added, Err(KeychainError::ItemExists)),
        "to add another must be refused because the item is there, got {added:?}"
    );
    assert!(
        written_over.is_ok(),
        "the item must be written over, got {written_over:?}"
    );
    for (moment, answer, expected) in [
        ("before the add", read, WRITTEN),
        ("after the add", read_again, WRITTEN),
        ("after the write", read_at_last, NEW),
    ] {
        assert!(
            matches!(&answer, Ok(Some(document)) if document.bytes() == expected),
            "{moment} the item must have the bytes that were written, got {answer:?}"
        );
    }
}
