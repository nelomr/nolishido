// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::Timestamp;

use super::ReleaseVersion;

/// The timestamp payload: the SHA-256 of the release manifest payload it binds, that manifest's
/// version and its own expiry.
#[derive(Debug)]
#[non_exhaustive]
pub struct TimestampDocument {
    manifest_sha256: [u8; 32],
    version: ReleaseVersion,
    expires_at: Timestamp,
}

impl TimestampDocument {
    /// The timestamp binding the release manifest of `version` whose payload hashes to
    /// `manifest_sha256`, expiring at `expires_at`.
    pub(crate) fn new(
        manifest_sha256: [u8; 32],
        version: ReleaseVersion,
        expires_at: Timestamp,
    ) -> Self {
        Self {
            manifest_sha256,
            version,
            expires_at,
        }
    }

    /// The SHA-256 of the release manifest payload bytes this timestamp binds.
    #[must_use]
    pub fn manifest_sha256(&self) -> [u8; 32] {
        self.manifest_sha256
    }

    /// The version of the release manifest this timestamp binds.
    #[must_use]
    pub fn version(&self) -> &ReleaseVersion {
        &self.version
    }

    /// When the timestamp expires.
    #[must_use]
    pub fn expires_at(&self) -> Timestamp {
        self.expires_at
    }
}
