// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Full flow at trace level logs no key" (store, G60): with a capturing logger at trace
//! level, a fresh keychain and an empty app data directory, the module `settings` is created,
//! migrated, closed, reopened and then opened with a wrong key; the captured records come from the
//! vault and the store and hold neither master key nor either file key, in hex or base64.

use crate::capturing_logger::{captured, install};
use crate::full_flow;
use crate::needles::forms_of;

/// The log targets of the two crates; a record's target is the crate name or one of its modules.
const TARGETS: [&str; 2] = ["nolishido_vault", "nolishido_store"];

#[test]
fn full_flow_at_trace_level_logs_no_key() {
    install().expect("the capturing logger is installed once");
    let app_data = tempfile::tempdir().expect("a temporary app data directory");

    let keys = full_flow::run(app_data.path()).expect("the full flow runs");

    let records = captured();
    for target in TARGETS {
        let module_prefix = format!("{target}::");
        assert!(
            records
                .iter()
                .any(|record| record.target == target || record.target.starts_with(&module_prefix)),
            "records from both targets must be captured, none came from {target}"
        );
    }
    let needles: Vec<_> = keys
        .iter()
        .flat_map(|key| forms_of(key.name, &key.bytes))
        .collect();
    let leaks: Vec<_> = needles
        .iter()
        .filter(|needle| {
            records.iter().any(|record| {
                record.message.contains(&needle.text) || record.target.contains(&needle.text)
            })
        })
        .map(|needle| needle.label.as_str())
        .collect();
    assert!(
        leaks.is_empty(),
        "no log record may hold key material, found: {leaks:?}"
    );
}
