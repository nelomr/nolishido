// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The rotations of a check and the next start, over a chain file in a temporary directory: they are
//! trusted again at that start, also when a later root version could not be fetched, and stay
//! trusted until the app closes when the chain file cannot be written, which is logged.

mod signed_root;

use std::fs;
use std::path::{Path, PathBuf};

use nolishido_trust::AwsLcSha256;
use tempfile::TempDir;

use super::super::super::file_root_chain_file::FileRootChainFile;
use super::super::super::root_chain_json::chain_file_bytes;
use super::super::super::root_chain_loading::load_trust_roots;
use super::super::glue_state::TrustState;
use super::super::recorded_warnings::warnings_of;
use super::walk_and_keep;
use crate::domain::{ReleaseSourceError, UpdaterError};
use crate::ports::ReleaseSource;
use signed_root::{FAKE_ALGORITHMS, root_envelope};

/// A release location that serves root version 2 and gives `after` when asked for version 3.
struct ServedRootTwo {
    after: fn() -> Result<Option<Vec<u8>>, ReleaseSourceError>,
}

impl ReleaseSource for ServedRootTwo {
    fn fetch(&self, path: &str) -> Result<Option<Vec<u8>>, ReleaseSourceError> {
        match path {
            "root/2.json" => Ok(Some(root_envelope(2))),
            "root/3.json" => (self.after)(),
            _ => Ok(None),
        }
    }
}

/// What an app with the embedded root version 1 trusts when it starts with the chain file at
/// `chain_path`.
fn started(chain_path: &Path) -> TrustState {
    let chain_file = FileRootChainFile::new(chain_path.to_owned());
    let (roots, chain) = load_trust_roots(
        &root_envelope(1),
        &chain_file,
        FAKE_ALGORITHMS,
        &AwsLcSha256,
    )
    .expect("the embedded root verifies");
    TrustState { roots, chain }
}

/// The root chain walk of one check of the app that trusts `trust` and keeps its chain at
/// `chain_path`.
fn walked(
    trust: &mut TrustState,
    source: &ServedRootTwo,
    chain_path: &Path,
) -> Result<(), UpdaterError> {
    let chain_file = FileRootChainFile::new(chain_path.to_owned());
    walk_and_keep(trust, source, &chain_file, FAKE_ALGORITHMS)
}

/// The version of the trusted root of `trust`.
fn trusted_version(trust: &TrustState) -> u64 {
    trust.roots.primary().root().version().get()
}

/// The path of a chain file whose directory is a file, so no system and no user can write it.
fn unwritable_chain_path(directory: &TempDir) -> PathBuf {
    let occupied = directory.path().join("occupied");
    fs::write(&occupied, b"a file").expect("a file in the place of the directory");
    occupied.join("root-chain.json")
}

#[test]
fn rotation_of_a_check_is_trusted_at_the_next_start() {
    let directory = TempDir::new().expect("a temporary directory");
    let chain_path = directory.path().join("root-chain.json");
    let source = ServedRootTwo { after: || Ok(None) };

    walked(&mut started(&chain_path), &source, &chain_path).expect("the walk ends at version 2");

    assert_eq!(
        trusted_version(&started(&chain_path)),
        2,
        "the root version a check rotated to must be trusted at the next start"
    );
}

#[test]
fn rotation_after_a_kept_one_is_trusted_at_the_next_start() {
    let directory = TempDir::new().expect("a temporary directory");
    let chain_path = directory.path().join("root-chain.json");
    let kept = chain_file_bytes(&[root_envelope(2)]).expect("the bytes of a chain file");
    fs::write(&chain_path, kept).expect("a chain file with root version 2");
    let source = ServedRootTwo {
        after: || Ok(Some(root_envelope(3))),
    };

    walked(&mut started(&chain_path), &source, &chain_path).expect("the walk ends at version 3");

    assert_eq!(
        trusted_version(&started(&chain_path)),
        3,
        "the chain file must hold the root version kept before and the one rotated to after it"
    );
}

#[test]
fn rotation_before_a_failed_fetch_is_kept() {
    let directory = TempDir::new().expect("a temporary directory");
    let chain_path = directory.path().join("root-chain.json");
    let mut trust = started(&chain_path);
    let source = ServedRootTwo {
        after: || Err(ReleaseSourceError),
    };

    let result = walked(&mut trust, &source, &chain_path);

    assert!(
        matches!(result, Err(UpdaterError::ReleaseUnavailable)),
        "a root version that cannot be fetched must fail the check, got {result:?}"
    );
    assert_eq!(
        trusted_version(&trust),
        2,
        "the root version rotated to before the failed fetch must stay trusted"
    );
    assert_eq!(
        trusted_version(&started(&chain_path)),
        2,
        "the root version rotated to before the failed fetch must be trusted at the next start"
    );
}

#[test]
fn rotation_stays_trusted_when_the_chain_file_cannot_be_written() {
    let directory = TempDir::new().expect("a temporary directory");
    let chain_path = unwritable_chain_path(&directory);
    let mut trust = started(&chain_path);
    let source = ServedRootTwo { after: || Ok(None) };

    let result = walked(&mut trust, &source, &chain_path);

    assert!(
        result.is_ok(),
        "a chain file that cannot be written must not fail the check, got {result:?}"
    );
    assert_eq!(
        trusted_version(&trust),
        2,
        "the root version rotated to must stay trusted until the app closes"
    );
    assert_eq!(
        trusted_version(&started(&chain_path)),
        1,
        "with no chain file written, the next start must trust the embedded root"
    );
}

#[test]
fn only_a_chain_file_that_cannot_be_written_is_logged() {
    let directory = TempDir::new().expect("a temporary directory");
    let unwritable = unwritable_chain_path(&directory);
    let writable = directory.path().join("root-chain.json");
    let source = ServedRootTwo { after: || Ok(None) };

    let [failed, written] = [&unwritable, &writable].map(|chain_path| {
        warnings_of(|| {
            let _ = walked(&mut started(chain_path), &source, chain_path);
        })
    });

    assert!(
        failed
            .iter()
            .any(|warning| warning.contains("root chain file not written")),
        "a chain file that cannot be written must leave a warning, got {failed:?}"
    );
    assert!(
        written.is_empty(),
        "a chain file that is written must leave no warning, got {written:?}"
    );
}
