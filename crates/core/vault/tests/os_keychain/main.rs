// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Edge tests of the `OsKeychain` adapter against the real OS keychain (tasks 5.3; G29, G30 H6,
//! G33). Covered: an item written, read back and deleted under a per-run bundle id (macOS and
//! Windows) and the vault scenario "Master key item is written with Local persistence" (Windows).
//!
//! Two independent locks keep them off every local machine, the owner's included: the whole crate
//! compiles to nothing unless `nolishido_os_keychain_tests` is set, which only the manually
//! dispatched `os-keychain-tests.yml` workflow does, and each test first asserts it runs on a
//! GitHub-hosted runner.
#![cfg(all(
    nolishido_os_keychain_tests,
    feature = "os-keychain",
    any(target_os = "macos", windows)
))]

mod delete_on_drop;
mod github_runner;
#[cfg(windows)]
mod master_key_item_is_written_with_local_persistence;
mod os_store;
mod write_read_back_and_delete;
