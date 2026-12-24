// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "A refused pragma fails on a store connection" (store): with the module `settings` opened in
//! the trust domain `app`, the returned connection gives a value to each refused pragma, with its name in
//! small letters, in capital letters, after `main.`, and with the value in parentheses. Each statement
//! fails, the files named to `cipher_profile` and `cipher_log` do not exist, and `temp_store` still
//! answers 0. The statements that did not fail are listed together in one failure.

use std::sync::Arc;

use nolishido_store::{ModuleName, Store};
use nolishido_vault::{AwsLcRandomBytes, BundleId, TrustDomainId, Vault};

use crate::memory_keychain::MemoryKeychain;
use crate::refused_pragmas::refused_pragmas;

const BUNDLE_ID: &str = "com.nolishido.shell";

/// The four forms of the statement that gives `value` to the pragma `name`.
fn forms(name: &str, value: &str) -> [String; 4] {
    [
        format!("PRAGMA {name} = {value}"),
        format!("PRAGMA {} = {value}", name.to_ascii_uppercase()),
        format!("PRAGMA main.{name} = {value}"),
        format!("PRAGMA {name}({value})"),
    ]
}

#[test]
fn a_refused_pragma_fails_on_a_store_connection() {
    let app_data = tempfile::tempdir().expect("a temporary app data directory");
    let profile = app_data.path().join("profile.txt");
    let log = app_data.path().join("log.txt");
    let pragmas = refused_pragmas(
        profile.to_str().expect("the temporary path is valid UTF-8"),
        log.to_str().expect("the temporary path is valid UTF-8"),
    );
    let app = TrustDomainId::new("app".to_owned()).expect("the trust domain id is valid");
    let settings = ModuleName::new("settings").expect("the module name is valid");
    let vault = Vault::new(
        BundleId::new(BUNDLE_ID.to_owned()).expect("the test bundle id is valid"),
        Arc::new(MemoryKeychain::default()),
        Arc::new(AwsLcRandomBytes),
    );
    let opened = Store::open(app_data.path(), settings, &[], &vault, &app)
        .expect("the store opens the module settings");

    let accepted: Vec<String> = pragmas
        .iter()
        .flat_map(|(name, value)| forms(name, value))
        .filter(|statement| opened.connection().execute_batch(statement).is_ok())
        .collect();
    let temp_store = opened
        .connection()
        .pragma_query_value(None, "temp_store", |row| row.get::<_, i64>(0));

    assert!(
        accepted.is_empty(),
        "each statement must fail, but these did not: {accepted:#?}"
    );
    assert!(
        !profile.exists(),
        "no file may be created by the refused cipher_profile"
    );
    assert!(
        !log.exists(),
        "no file may be created by the refused cipher_log"
    );
    assert_eq!(temp_store, Ok(0), "temp_store must keep its first value");
}
