// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "ATTACH is refused on a store connection" (store, G47, G52): with the module `settings`
//! opened in the trust domain `app`, the returned connection running `ATTACH` of a new file in the
//! app data directory with `KEY ''` (which would write an unencrypted file) fails, and no file is
//! created. Both forms are run: the file name as a bound parameter (`app/other.db`) and as a string
//! literal (`app/literal.db`), since the engine reports them to the authorizer differently.

use std::sync::Arc;

use nolishido_store::{ModuleName, Store};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn attach_is_refused_on_a_store_connection() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let other_path = app_data.path().join("app").join("other.db");
    let literal_path = app_data.path().join("app").join("literal.db");
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let opened = Store::open(app_data.path(), settings, &[], &vault, &app)
        .expect("the store opens the module settings");
    let other = other_path
        .to_str()
        .expect("the temporary path is valid UTF-8");
    // Temporary directory paths hold no single quote, so the literal needs no escaping.
    let literal_sql = format!(
        "ATTACH DATABASE '{}' AS lit KEY ''",
        literal_path
            .to_str()
            .expect("the temporary path is valid UTF-8")
    );

    let attached = opened
        .connection()
        .execute("ATTACH DATABASE ?1 AS other KEY ''", [other]);
    let attached_literal = opened.connection().execute(&literal_sql, []);

    assert!(
        attached.is_err(),
        "ATTACH of a new file with KEY '' must fail, got {attached:?}"
    );
    assert!(
        !other_path.exists(),
        "no file may be created by the refused ATTACH"
    );
    assert!(
        attached_literal.is_err(),
        "ATTACH of a new file named by a literal with KEY '' must fail, got {attached_literal:?}"
    );
    assert!(
        !literal_path.exists(),
        "no file may be created by the refused literal ATTACH"
    );
}
