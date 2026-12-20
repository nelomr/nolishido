// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Master key item is written with Local persistence" (vault, Windows only): the Credential
//! Manager entry the vault creates for the trust domain `app` has `Local` persistence, read back
//! from the stored credential as the spike did (`get_attributes`, key `persistence`).

use std::sync::Arc;

use keyring_core::Entry;
use nolishido_vault::{
    AwsLcRandomBytes, BundleId, FileId, FilesExist, KeyProvider, OsKeychain, TrustDomainId, Vault,
};

use crate::delete_on_drop::DeleteOnDrop;
use crate::github_runner::{assert_github_hosted_runner, per_run_bundle_id};
use crate::os_store::os_store;

const ACCOUNT: &str = "master-key.app";

#[test]
fn master_key_item_is_written_with_local_persistence() {
    assert_github_hosted_runner();
    let service = per_run_bundle_id("master-key-local-persistence")
        .expect("GitHub Actions sets the run id and attempt");
    let store = os_store().expect("the Credential Manager store opens");
    let item = DeleteOnDrop(
        Entry::new_in_store(&store, &service, ACCOUNT).expect("the entry specifier is valid"),
    );
    let vault = Vault::new(
        BundleId::new(service).expect("the per-run bundle id is valid"),
        Arc::new(OsKeychain::new()),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = FileId::new("settings".to_owned()).expect("the file id is valid");

    let file_key = vault.file_key(&app, &settings, FilesExist::No);
    assert!(
        file_key.is_ok(),
        "the vault creates the master key item of the trust domain app"
    );

    let attributes = item
        .0
        .get_attributes()
        .expect("the Credential Manager holds the master key item");
    assert_eq!(
        attributes.get("persistence").map(String::as_str),
        Some("Local"),
        "the master key item has Local persistence, never the roaming Enterprise one"
    );
}
