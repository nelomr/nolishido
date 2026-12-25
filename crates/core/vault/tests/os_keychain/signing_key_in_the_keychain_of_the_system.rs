// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Signing key in the keychain of the system" (vault): one vault makes the signing key `first`
//! in the OS keychain, and another one gives the same public key, makes a good signature of 5 bytes and
//! refuses to make the key again. On Windows the item has `Local` persistence, read back from the stored
//! credential (`get_attributes`, key `persistence`).

use std::sync::Arc;

use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};
use nolishido_vault::{BundleId, OsKeychain, SigningKeyName, Vault, VaultError};

use crate::delete_on_drop::DeleteOnDrop;
use crate::github_runner::{assert_github_hosted_runner, per_run_bundle_id};
use crate::os_store::{OsItem, persistence};

const ACCOUNT: &str = "signing-key.first";

const BYTES: &[u8; 5] = b"notes";

#[test]
fn signing_key_in_the_keychain_of_the_system() {
    assert_github_hosted_runner();
    let service =
        per_run_bundle_id("signing-key").expect("GitHub Actions sets the run id and attempt");
    let item = DeleteOnDrop(OsItem::new(&service, ACCOUNT).expect("the OS credential store opens"));
    let bundle_id = BundleId::new(service).expect("the per-run bundle id is valid");
    let first = SigningKeyName::new("first".to_owned()).expect("the name is valid");
    let one = Vault::new(bundle_id.clone(), Arc::new(OsKeychain::new()));
    let another = Vault::new(bundle_id, Arc::new(OsKeychain::new()));

    let made = one
        .make_signing_key(&first)
        .expect("the vault makes the key in the OS keychain");
    let asked = another.signing_public_key(&first);
    let signature = another
        .sign(&first, BYTES)
        .expect("another vault signs with the key");
    let made_again = another.make_signing_key(&first);

    assert!(
        matches!(asked, Ok(Some(public_key)) if public_key == made),
        "another vault must give the public key that was made, {made:02x?}, got {asked:02x?}"
    );
    assert!(
        UnparsedPublicKey::new(&ED25519, made)
            .verify(BYTES, &signature)
            .is_ok(),
        "the signature must be good for the public key that was made"
    );
    assert!(
        matches!(made_again, Err(VaultError::SigningKeyExists)),
        "making the key again must be refused because it exists, got {made_again:?}"
    );
    assert_local_persistence_on_windows(&item.0);
}

/// Fails on Windows when the stored credential of `item` has not `Local` persistence. macOS has no such
/// attribute.
fn assert_local_persistence_on_windows(item: &OsItem) {
    if cfg!(windows) {
        assert_eq!(
            persistence(item).as_deref(),
            Some("Local"),
            "the item must have Local persistence, never the roaming Enterprise one"
        );
    }
}
