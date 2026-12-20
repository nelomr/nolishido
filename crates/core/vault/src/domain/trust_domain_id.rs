// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::VaultError;
use super::id_pattern::is_short_id;

/// The Windows reserved device names that match the trust domain id pattern; refused on every OS so
/// an id valid on macOS never fails on Windows, where it names the store's subdirectory.
const WINDOWS_RESERVED_NAMES: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// The scope of one master key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrustDomainId(String);

impl TrustDomainId {
    /// Builds a trust domain id from `id`.
    ///
    /// # Errors
    ///
    /// [`VaultError::InvalidId`] when `id` does not match `^[a-z][a-z0-9-]{0,31}$` or is a Windows
    /// reserved device name.
    pub fn new(id: String) -> Result<Self, VaultError> {
        if is_short_id(&id) && !WINDOWS_RESERVED_NAMES.contains(&id.as_str()) {
            Ok(Self(id))
        } else {
            Err(VaultError::InvalidId)
        }
    }

    /// The id text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
