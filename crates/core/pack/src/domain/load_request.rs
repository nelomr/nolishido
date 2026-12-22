// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{PackId, RoleKeys, Version};

/// What the caller asks to load: what it recorded when the pack was installed, the envelope bytes
/// it kept and the keys of the pack's publisher.
pub struct LoadRequest<'a> {
    pack: PackId,
    version: Version,
    sha256: [u8; 32],
    envelope: &'a [u8],
    publisher_keys: &'a RoleKeys,
}

impl<'a> LoadRequest<'a> {
    /// The request to load the pack recorded as `pack`, `version` and `sha256` from `envelope`,
    /// given the `publisher_keys` that signed it.
    #[must_use]
    pub fn new(
        pack: PackId,
        version: Version,
        sha256: [u8; 32],
        envelope: &'a [u8],
        publisher_keys: &'a RoleKeys,
    ) -> Self {
        Self {
            pack,
            version,
            sha256,
            envelope,
            publisher_keys,
        }
    }

    /// The recorded pack id.
    pub(crate) fn pack(&self) -> &PackId {
        &self.pack
    }

    /// The recorded pack version.
    pub(crate) fn version(&self) -> Version {
        self.version
    }

    /// The recorded SHA-256 of the envelope.
    pub(crate) fn sha256(&self) -> [u8; 32] {
        self.sha256
    }

    /// The pack envelope bytes.
    pub(crate) fn envelope(&self) -> &'a [u8] {
        self.envelope
    }

    /// The keys of the pack's publisher.
    pub(crate) fn publisher_keys(&self) -> &'a RoleKeys {
        self.publisher_keys
    }
}
