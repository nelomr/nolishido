// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "A migration that gives a value to a refused pragma is refused" (store): in an empty app
//! data directory, for each refused pragma, a module whose only migration gives it a value. Each open
//! fails with the migration error naming position 1, and the files named to `cipher_profile` and
//! `cipher_log` do not exist. The pragmas that were not refused are listed together in one failure.

use std::sync::Arc;

use nolishido_store::{Migration, ModuleName, Store, StoreError};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;
use crate::refused_pragmas::refused_pragmas;

const BUNDLE_ID: &str = "com.nolishido.shell";

/// The only migration of a module: it gives `value` to the pragma `name`.
fn pragma_migration(name: &str, value: &str) -> &'static [Migration] {
    let sql = format!("PRAGMA {name} = {value};");
    Box::leak(Box::new([Migration { sql: sql.leak() }]))
}

#[test]
fn a_migration_that_gives_a_value_to_a_refused_pragma_is_refused() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let profile = app_data.path().join("profile.txt");
    let log = app_data.path().join("log.txt");
    let pragmas = refused_pragmas(
        profile.to_str().expect("the temporary path is valid UTF-8"),
        log.to_str().expect("the temporary path is valid UTF-8"),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );

    let mut not_refused = Vec::new();
    for (number, (name, value)) in pragmas.iter().enumerate() {
        let module =
            ModuleName::new(&format!("module-{number}")).expect("the module name is valid");
        let migrations = pragma_migration(name, value);
        let error = Store::open(app_data.path(), module, migrations, &vault, &app).err();
        if !matches!(error, Some(StoreError::Migration { position: 1, .. })) {
            not_refused.push(format!("{name}: {error:?}"));
        }
    }

    assert!(
        not_refused.is_empty(),
        "opening must fail with Migration {{ position: 1 }} for each pragma, got {not_refused:#?}"
    );
    assert!(
        !profile.exists(),
        "no file may be created by the refused cipher_profile"
    );
    assert!(
        !log.exists(),
        "no file may be created by the refused cipher_log"
    );
}
