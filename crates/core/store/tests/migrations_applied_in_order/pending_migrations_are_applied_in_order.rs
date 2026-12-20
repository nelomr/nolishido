// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Pending migrations are applied in order" (store, Q11): with a new `settings.db` in
//! the trust domain `app` and a module with three migrations, opening the module leaves
//! `user_version` at 3 and the rows of `ran` show the three ran in order.

use std::sync::Arc;

use nolishido_store::{ModuleName, Store};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;
use crate::ran_migrations::{MIGRATIONS, ran_positions, user_version};

const BUNDLE_ID: &str = "com.nolishido.shell";

#[test]
fn pending_migrations_are_applied_in_order() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");

    let opened = Store::open(app_data.path(), settings, MIGRATIONS, &vault, &app)
        .expect("the store opens the module settings");

    assert_eq!(user_version(&opened), Ok(3), "user_version must be 3");
    assert_eq!(
        ran_positions(&opened),
        Ok(vec![1, 2, 3]),
        "the three migrations must have run in order"
    );
}
