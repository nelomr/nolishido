// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::VaultError;
use super::id_pattern::is_short_id;

/// The id of one store file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileId(String);

impl FileId {
    /// Builds a file id from `id`.
    ///
    /// # Errors
    ///
    /// [`VaultError::InvalidId`] when `id` does not match `^[a-z][a-z0-9-]{0,31}$`.
    pub fn new(id: String) -> Result<Self, VaultError> {
        if is_short_id(&id) {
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
