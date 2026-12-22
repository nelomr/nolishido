// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{UpdaterError, VerifiedUpdate};

/// The current release, verified by its manifest and a fresh timestamp. It says nothing of what the
/// plugin offers.
#[derive(Debug)]
#[non_exhaustive]
pub struct VerifiedRelease {
    manifest_envelope: Vec<u8>,
    update: Result<VerifiedUpdate, UpdaterError>,
}

impl VerifiedRelease {
    /// The release whose verified manifest came in `manifest_envelope`, with the `update` it is for
    /// the running app or the reason why it is none.
    pub(crate) fn new(
        manifest_envelope: Vec<u8>,
        update: Result<VerifiedUpdate, UpdaterError>,
    ) -> Self {
        Self {
            manifest_envelope,
            update,
        }
    }

    /// The bytes of the release manifest envelope that was verified.
    #[must_use]
    pub fn manifest_envelope(&self) -> &[u8] {
        &self.manifest_envelope
    }

    /// The update to this release.
    ///
    /// # Errors
    ///
    /// [`UpdaterError::NotNewer`] or [`UpdaterError::TargetMissing`]: the release is current and is
    /// not an update.
    pub fn into_update(self) -> Result<VerifiedUpdate, UpdaterError> {
        self.update
    }
}
