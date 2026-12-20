// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{Digest, TrustError};

use super::{CheckedArtifact, UpdaterError, VerifiedUpdate};

/// Checks the downloaded `artifact` against the running target of `update`: its size first, then its
/// SHA-256.
///
/// # Errors
///
/// [`UpdaterError::ArtifactSizeMismatch`] or [`UpdaterError::ArtifactHashMismatch`] when the artifact
/// differs from the target, and [`UpdaterError::Trust`] when the digest is unavailable.
pub fn check_artifact(
    update: &VerifiedUpdate,
    artifact: Vec<u8>,
    digest: &dyn Digest,
) -> Result<CheckedArtifact, UpdaterError> {
    if u64::try_from(artifact.len()).ok() != Some(update.size()) {
        return Err(UpdaterError::ArtifactSizeMismatch);
    }
    let sha256 = digest
        .sha256(&artifact)
        .map_err(|_| TrustError::DigestUnavailable)?;
    if sha256 != update.sha256() {
        return Err(UpdaterError::ArtifactHashMismatch);
    }
    Ok(CheckedArtifact::new(artifact))
}
