// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Why the OS keychain could not serve a request.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum KeychainError {
    /// The OS keychain could not be read or written.
    #[error("the OS keychain could not be read or written")]
    Unavailable,
    /// The keychain already has this item, and it was not replaced. Only
    /// [`KeychainStore::add`](crate::KeychainStore::add) answers it.
    #[error("the OS keychain already has this item")]
    ItemExists,
}
