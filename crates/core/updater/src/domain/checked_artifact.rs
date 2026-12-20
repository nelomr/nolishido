// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// An artifact whose size and SHA-256 match its verified update; built only by `check_artifact`.
#[derive(Debug)]
#[non_exhaustive]
pub struct CheckedArtifact {
    bytes: Vec<u8>,
}

impl CheckedArtifact {
    /// The artifact `bytes`, already checked against their verified update.
    pub(crate) fn new(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    /// The checked bytes, consuming the artifact so they are handed to the installer once.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}
