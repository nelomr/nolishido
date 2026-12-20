// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The root chain file on disk, in a temporary directory: a missing file reads nothing, and a
//! replaced file reads back exactly the last bytes written.

use tempfile::TempDir;

use super::FileRootChainFile;
use crate::ports::RootChainFile;

/// The chain file `root-chain.json` in `directory`.
fn chain_file(directory: &TempDir) -> FileRootChainFile {
    FileRootChainFile::new(directory.path().join("root-chain.json"))
}

#[test]
fn missing_chain_file_reads_nothing() {
    let directory = TempDir::new().expect("a temporary directory");

    assert!(
        matches!(chain_file(&directory).read(), Ok(None)),
        "a missing chain file must read nothing"
    );
}

#[test]
fn replaced_chain_file_reads_back_the_written_bytes() {
    let directory = TempDir::new().expect("a temporary directory");
    let file = chain_file(&directory);
    file.replace(b"[\"envelope\"]")
        .expect("the chain file replaced");

    assert_eq!(
        file.read().ok(),
        Some(Some(b"[\"envelope\"]".to_vec())),
        "a replaced chain file must read back the bytes written"
    );
}

#[test]
fn replace_overwrites_the_previous_bytes() {
    let directory = TempDir::new().expect("a temporary directory");
    let file = chain_file(&directory);
    file.replace(b"[\"first envelope\",\"second envelope\"]")
        .expect("the chain file replaced");
    file.replace(b"[\"first envelope\"]")
        .expect("the chain file replaced again");

    assert_eq!(
        file.read().ok(),
        Some(Some(b"[\"first envelope\"]".to_vec())),
        "a replaced chain file must hold only the last bytes written"
    );
}
