// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The roots in force at the start of an app with the embedded root version 1 and a chain file in a
//! temporary directory: with the versions they replaced, or with none when the file is ignored.

use std::fs;

use tempfile::TempDir;

use super::super::super::root_chain_json::chain_file_bytes;
use super::super::root_versions::{RootVersions, root_versions};
use super::super::signed_root::{root_envelope, root_envelope_of_another_key};
use super::super::started_trust::started;

/// The versions in force when the app starts with a chain file that holds `envelopes`.
fn in_force_after_starting_with(envelopes: &[Vec<u8>]) -> RootVersions {
    let directory = TempDir::new().expect("a temporary directory");
    let chain_path = directory.path().join("root-chain.json");
    let kept = chain_file_bytes(envelopes).expect("the bytes of a chain file");
    fs::write(&chain_path, kept).expect("the chain file");
    root_versions(&started(&chain_path).published.current())
}

#[test]
fn roots_of_the_kept_chain_are_in_force_at_the_start() {
    let in_force = in_force_after_starting_with(&[root_envelope(2), root_envelope(3)]);

    assert_eq!(
        in_force,
        (3, vec![1, 2]),
        "the last version of the chain file must be in force, with those it replaced before it"
    );
}

#[test]
fn ignored_chain_file_leaves_no_earlier_root() {
    let in_force =
        in_force_after_starting_with(&[root_envelope(2), root_envelope_of_another_key(3)]);

    assert_eq!(
        in_force,
        (1, Vec::new()),
        "a chain file that does not verify whole must leave the embedded root and none before it"
    );
}
