// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Invalid module name is refused" (store, Q11): asking the store to open the module
//! `../settings`, `Settings` or an empty name over an empty app data directory is refused with the
//! invalid-module-name error, and the directory stays empty.

use std::fs;
use std::sync::Arc;

use nolishido_store::{ModuleName, Store, StoreError};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn invalid_module_name_is_refused() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");

    for invalid in ["../settings", "Settings", ""] {
        let opened = ModuleName::new(invalid)
            .and_then(|module| Store::open(app_data.path(), module, &[], &vault, &app));

        assert!(
            matches!(opened, Err(StoreError::InvalidModuleName)),
            "module {invalid:?} must be refused with the invalid-module-name error, got {opened:?}"
        );
        drop(opened);
        assert!(
            fs::read_dir(app_data.path())
                .expect("the app data directory can be listed")
                .next()
                .is_none(),
            "the app data directory must stay empty after module {invalid:?}"
        );
    }
}
