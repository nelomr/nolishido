// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Keychain of the system that does not open" (vault, macOS only): with no file descriptor left
//! in the process, `OsKeychain` answers an item that nobody made with the error of the keychain, and not
//! that there is none. It writes nothing, and the runner of the tests gives it a process of its own.

use std::fs::File;
use std::io::Error;

use nolishido_vault::{KeychainError, KeychainStore, OsKeychain};

use crate::github_runner::{assert_github_hosted_runner, per_run_bundle_id};

/// The code of macOS when the process has no file descriptor left (`EMFILE`).
const NO_DESCRIPTOR_LEFT: i32 = 24;

#[test]
fn keychain_of_the_system_that_does_not_open() {
    assert_github_hosted_runner();
    let service =
        per_run_bundle_id("does-not-open").expect("GitHub Actions sets the run id and attempt");
    let (descriptors, refusal) = every_descriptor();

    let answer = OsKeychain::new().read(&service, "master-key.app");

    // Freed before the assertions, which need some to report a failure.
    drop(descriptors);
    assert_eq!(
        refusal.raw_os_error(),
        Some(NO_DESCRIPTOR_LEFT),
        "the process must have run out of file descriptors"
    );
    assert!(
        matches!(answer, Err(KeychainError::Unavailable)),
        "the answer must be the error of the keychain, got {answer:?}"
    );
}

/// Every file descriptor that this process can still take, and the error that ended the taking.
fn every_descriptor() -> (Vec<File>, Error) {
    let mut taken = Vec::new();
    loop {
        match File::open("/dev/null") {
            Ok(file) => taken.push(file),
            Err(error) => return (taken, error),
        }
    }
}
