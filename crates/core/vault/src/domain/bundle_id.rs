// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::VaultError;
use super::id_pattern::is_dotted_id;

/// The app's bundle id: the keychain service name of its master keys.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BundleId(String);

impl BundleId {
    /// Builds a bundle id from `id`.
    ///
    /// # Errors
    ///
    /// [`VaultError::InvalidId`] when `id` does not match `^[a-z][a-z0-9-]*(\.[a-z][a-z0-9-]*)+$`.
    pub fn new(id: String) -> Result<Self, VaultError> {
        if is_dotted_id(&id) {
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
