// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "A migration that attaches is refused" (store): with an empty app data directory and a
//! module `settings` whose only migration runs `ATTACH` of a new file in that directory and creates a
//! table in it, opening fails with the migration error naming position 1, and the attached file does
//! not exist. Both forms are run, each in its own directory: with no key and with `KEY ''`, since the
//! engine gives the attached file another key in each (that of the module file, or none).

use std::sync::Arc;

use nolishido_store::{Migration, ModuleName, Store, StoreError};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;

const BUNDLE_ID: &str = "com.nolishido.shell";

/// The only migration of the module: it attaches `path` with `key_clause` and creates a table in it.
fn attaching_migration(path: &str, key_clause: &str) -> &'static [Migration] {
    // Temporary directory paths hold no single quote, so the literal needs no escaping.
    let sql =
        format!("ATTACH DATABASE '{path}' AS other{key_clause}; CREATE TABLE other.copied (x);");
    Box::leak(Box::new([Migration { sql: sql.leak() }]))
}

#[test]
fn a_migration_that_attaches_is_refused() {
    for (form, key_clause) in [("no key", ""), ("KEY ''", " KEY ''")] {
        let app_data = tempfile::tempdir().expect("a temporary app data directory");
        let attached = app_data.path().join("other.db");
        let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
        let settings = ModuleName::new("settings").expect("the module name is valid");
        let vault = Vault::new(
            BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
            Arc::new(MemoryKeychain::default()),
            Arc::new(AwsLcRandomBytes),
        );
        let migrations = attaching_migration(
            attached
                .to_str()
                .expect("the temporary path is valid UTF-8"),
            key_clause,
        );

        let error = Store::open(app_data.path(), settings, migrations, &vault, &app).err();

        assert!(
            matches!(error, Some(StoreError::Migration { position: 1, .. })),
            "opening must fail with Migration {{ position: 1 }} for ATTACH with {form}, got {error:?}"
        );
        assert!(
            !attached.exists(),
            "no file may be created by the refused ATTACH with {form}"
        );
    }
}
