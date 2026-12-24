// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Printed connection holds no path" (store): with the module `settings` opened in the
//! trust domain `app`, the returned connection formatted with `Debug` gives a text that holds no part
//! of the path of the file. The exact text is asked for, since a path can be printed in more than one
//! form: escaped on Windows, and with or without `/private` on macOS.

use std::sync::Arc;

use nolishido_store::{ModuleName, Store};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn printed_connection_holds_no_path() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let opened = Store::open(app_data.path(), settings, &[], &vault, &app)
        .expect("the store opens the module settings");

    let printed = format!("{opened:?}");

    assert_eq!(
        printed, "StoreConnection { .. }",
        "the printed connection must hold no part of the path of its file"
    );
}
