// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Download checked against the manifest" (the size is checked before the hash).
//! Each test verifies an update whose `darwin-aarch64` target names the SHA-256 and size of
//! `ARTIFACT`, then checks a served artifact: one that differs from it installs nothing, and
//! `ARTIFACT` itself is installed byte for byte.

use nolishido_trust::AwsLcSha256;
use nolishido_updater::{CheckedArtifact, UpdaterError, VerifiedUpdate, check_artifact};

use crate::release_pair::ReleasePair;
use crate::release_payloads::{NOW, manifest, with_artifact};
use crate::trusted_root::NolishidoRoles;

/// The artifact the verified update's target names.
const ARTIFACT: &[u8] = b"nolishido update artifact 0.4.0 for darwin-aarch64";

/// The update of the valid pair whose `darwin-aarch64` target names `ARTIFACT`, as
/// `verify_release` answers it at `NOW`.
fn update_naming_the_artifact() -> Result<VerifiedUpdate, UpdaterError> {
    let roles = NolishidoRoles::seeded();
    ReleasePair::bound(&roles, with_artifact(manifest(), ARTIFACT)).verified_at(&roles, NOW)
}

#[test]
fn download_with_another_hash_installs_nothing() {
    let update = update_naming_the_artifact().expect("the update naming the artifact is verified");
    let mut served = ARTIFACT.to_vec();
    served[ARTIFACT.len() - 1] ^= 0x01;

    let result = check_artifact(&update, served, &AwsLcSha256);

    assert!(
        matches!(result, Err(UpdaterError::ArtifactHashMismatch)),
        "expected ArtifactHashMismatch, got {result:?}"
    );
}

#[test]
fn download_with_another_size_installs_nothing() {
    let update = update_naming_the_artifact().expect("the update naming the artifact is verified");
    let longer = [ARTIFACT, b"!"].concat();
    let shorter = ARTIFACT[..ARTIFACT.len() - 1].to_vec();

    let results: Vec<_> = [("longer", longer), ("shorter", shorter)]
        .into_iter()
        .map(|(form, served)| (form, check_artifact(&update, served, &AwsLcSha256)))
        .collect();

    let not_refused_for_size: Vec<_> = results
        .iter()
        .filter(|(_, result)| !matches!(result, Err(UpdaterError::ArtifactSizeMismatch)))
        .collect();
    assert!(
        not_refused_for_size.is_empty(),
        "expected ArtifactSizeMismatch for every form, got {not_refused_for_size:?}"
    );
}

#[test]
fn download_matching_the_manifest_is_installed_as_downloaded() {
    let update = update_naming_the_artifact().expect("the update naming the artifact is verified");

    let installed =
        check_artifact(&update, ARTIFACT.to_vec(), &AwsLcSha256).map(CheckedArtifact::into_bytes);

    assert!(
        installed.as_deref().is_ok_and(|bytes| bytes == ARTIFACT),
        "expected the matching download accepted and installed byte for byte, got {installed:?}"
    );
}
