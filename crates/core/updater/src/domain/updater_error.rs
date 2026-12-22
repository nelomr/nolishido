// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::TrustError;

/// Why an update was refused.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum UpdaterError {
    /// An envelope, trust or port failure, as the trust chain reports it.
    #[error(transparent)]
    Trust(#[from] TrustError),
    /// The release manifest is not well formed.
    #[error("release manifest refused as malformed")]
    ManifestMalformed,
    /// The update response carries no release manifest object.
    #[error("update refused: no release manifest")]
    ManifestMissing,
    /// The timestamp is not well formed.
    #[error("timestamp refused as malformed")]
    TimestampMalformed,
    /// No timestamp was found at the release location.
    #[error("update refused: no timestamp")]
    TimestampMissing,
    /// The timestamp names another manifest hash or version.
    #[error("timestamp refused: it binds another release manifest")]
    TimestampNotBound,
    /// The release manifest's `expires_at` is at or before the current time.
    #[error("release manifest refused: expired")]
    ManifestExpired,
    /// The timestamp's `expires_at` is at or before the current time.
    #[error("timestamp refused: expired")]
    TimestampExpired,
    /// The release version is lower than the newest one verified or than the running version.
    #[error("release manifest refused: it is older than one already known")]
    Rollback,
    /// The release version is not newer than the running version.
    #[error("update refused: the release is not newer than the running version")]
    NotNewer,
    /// The release manifest has no target for the running platform.
    #[error("update refused: no target for the running platform")]
    TargetMissing,
    /// The offered url is not the running target's url.
    #[error("update refused: the offered url differs from the release manifest")]
    UrlMismatch,
    /// The offered version is not the release manifest version.
    #[error("update refused: the offered version differs from the release manifest")]
    VersionMismatch,
    /// The downloaded artifact's size is not the target's size.
    #[error("artifact refused: its size differs from the release manifest")]
    ArtifactSizeMismatch,
    /// The downloaded artifact's SHA-256 is not the target's hash.
    #[error("artifact refused: its SHA-256 differs from the release manifest")]
    ArtifactHashMismatch,
    /// The release location could not be reached.
    #[error("update refused: the release location is unavailable")]
    ReleaseUnavailable,
}
