// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::VaultError;
use super::id_pattern::is_short_id;

/// The name of one signing key, chosen by the caller: `^[a-z][a-z0-9-]{0,31}$`.
///
/// Only lower case, since Windows does not tell the case of the name of a keychain item: two names
/// that differed only in case would be one item. Another name is another key, so never change it
/// while its key is in use.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SigningKeyName(String);

impl SigningKeyName {
    /// Builds the name of a signing key from `name`.
    ///
    /// # Errors
    ///
    /// [`VaultError::InvalidId`] when `name` does not match `^[a-z][a-z0-9-]{0,31}$`.
    pub fn new(name: String) -> Result<Self, VaultError> {
        if is_short_id(&name) {
            Ok(Self(name))
        } else {
            Err(VaultError::InvalidId)
        }
    }

    /// The name text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
