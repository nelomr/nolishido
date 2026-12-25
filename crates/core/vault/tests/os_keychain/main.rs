// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Edge tests of the `OsKeychain` adapter against the real OS keychain. Covered: an item written, read
//! back and deleted under a per-run bundle id (macOS and Windows), and the vault scenarios "Signing key in
//! the keychain of the system" and "Item that is there in the keychain of the system" (macOS and Windows),
//! "Keychain of the system that does not open" (macOS) and "Master key item is written with Local
//! persistence" (Windows).
//!
//! Two independent locks keep them off every local machine: the whole crate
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
mod item_of_version_0_5_0;
mod item_that_is_there_in_the_keychain_of_the_system;
#[cfg(target_os = "macos")]
mod keychain_of_the_system_that_does_not_open;
#[cfg(windows)]
mod master_key_item_is_written_with_local_persistence;
mod os_store;
mod signing_key_in_the_keychain_of_the_system;
mod write_read_back_and_delete;
