// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the answers of the macOS keychain mean, and which names it is asked for. No call to the system.

use crate::domain::KeychainError;

#[cfg(test)]
mod tests;

/// `errSecItemNotFound`: there is no item.
const ITEM_NOT_FOUND: i32 = -25300;

/// `errSecDuplicateItem`: the item is there already.
const DUPLICATE_ITEM: i32 = -25299;

/// Whether `service` and `account` name one item. macOS takes an empty one as "any", and would give an
/// item of somebody else.
///
/// # Errors
///
/// [`KeychainError::Unavailable`] when either is empty.
pub(super) fn check_names(service: &str, account: &str) -> Result<(), KeychainError> {
    if service.is_empty() || account.is_empty() {
        return Err(KeychainError::Unavailable);
    }
    Ok(())
}

/// What a find that failed with `code` found: `None`, there is no item.
///
/// # Errors
///
/// [`KeychainError::Unavailable`] when `code` does not say that there is no item.
pub(super) fn failed_find<T>(code: i32) -> Result<Option<T>, KeychainError> {
    match code {
        ITEM_NOT_FOUND => Ok(None),
        _ => Err(KeychainError::Unavailable),
    }
}

/// Why an item was not added, by the `code` of the failure: [`KeychainError::ItemExists`] when it is
/// there already, [`KeychainError::Unavailable`] for any other.
pub(super) fn failed_add(code: i32) -> KeychainError {
    match code {
        DUPLICATE_ITEM => KeychainError::ItemExists,
        _ => KeychainError::Unavailable,
    }
}
