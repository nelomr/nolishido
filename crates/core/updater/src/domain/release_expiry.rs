// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{MetadataKind, Timestamp, TrustError, VerifiedRoot};

use super::{ReleaseManifest, TimestampDocument, UpdaterError};

/// Accepts the trusted primary root `root` when it has not expired at `now`; it runs after
/// the root chain walk, which verifies through expired roots, so a published rotation repairs it.
///
/// # Errors
///
/// [`UpdaterError::Trust`] with `TrustError::Expired(MetadataKind::Root)` when the root's
/// `expires_at` is at or before `now`.
pub(crate) fn require_root_fresh(root: &VerifiedRoot, now: Timestamp) -> Result<(), UpdaterError> {
    refuse_expired(
        root.expires_at(),
        now,
        UpdaterError::Trust(TrustError::Expired(MetadataKind::Root)),
    )
}

/// Accepts the release manifest `manifest` and its timestamp `timestamp` when neither has expired
/// at `now`.
///
/// # Errors
///
/// [`UpdaterError::ManifestExpired`] or [`UpdaterError::TimestampExpired`] when that document's
/// `expires_at` is at or before `now`.
pub(crate) fn require_fresh(
    manifest: &ReleaseManifest,
    timestamp: &TimestampDocument,
    now: Timestamp,
) -> Result<(), UpdaterError> {
    refuse_expired(manifest.expires_at(), now, UpdaterError::ManifestExpired)?;
    refuse_expired(timestamp.expires_at(), now, UpdaterError::TimestampExpired)
}

/// `refusal` when `expires_at` is at or before `now`, the trust chain's expiry rule.
fn refuse_expired(
    expires_at: Timestamp,
    now: Timestamp,
    refusal: UpdaterError,
) -> Result<(), UpdaterError> {
    if now >= expires_at {
        return Err(refusal);
    }
    Ok(())
}
