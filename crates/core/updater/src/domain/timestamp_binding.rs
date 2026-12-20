// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{Digest, TrustError};

use super::{ReleaseManifest, TimestampDocument, UpdaterError};

/// Accepts `timestamp` when it binds the release manifest `manifest` parsed from `manifest_payload`:
/// the SHA-256 of the payload bytes is its `manifest_sha256` and the manifest's version is its
/// `version`.
///
/// # Errors
///
/// [`UpdaterError::TimestampNotBound`] when the timestamp names another manifest hash or version,
/// and [`UpdaterError::Trust`] when the digest is unavailable.
pub(crate) fn require_binding(
    manifest_payload: &[u8],
    manifest: &ReleaseManifest,
    timestamp: &TimestampDocument,
    digest: &dyn Digest,
) -> Result<(), UpdaterError> {
    let manifest_sha256 = digest
        .sha256(manifest_payload)
        .map_err(|_| TrustError::DigestUnavailable)?;
    let bound =
        timestamp.manifest_sha256() == manifest_sha256 && timestamp.version() == manifest.version();
    if bound {
        Ok(())
    } else {
        Err(UpdaterError::TimestampNotBound)
    }
}
