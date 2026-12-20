// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Open stage 5, first statement: hands the file key to the engine as a raw key.

use nolishido_vault::FileKey;
use rusqlite::Connection;
use zeroize::Zeroizing;

use crate::StoreError;

/// The text before the key's hex digits.
const PRAGMA_PREFIX: &str = "PRAGMA key = \"x'";

/// The text after the key's hex digits.
const PRAGMA_SUFFIX: &str = "'\"";

/// Runs `PRAGMA key = "x'<64 hex>'"` with `key` on `connection`. The pragma text is built in a
/// zeroized buffer whose capacity is reserved up front, so no reallocation leaves a copy behind; the
/// engine binding copies it into its own C string, which is not zeroized (design.md "Risks").
///
/// # Errors
///
/// [`StoreError::Sqlite`] with the engine's error code alone, never the pragma text.
pub(crate) fn apply_key(connection: &Connection, key: &FileKey) -> Result<(), StoreError> {
    let hex = key.expose_hex();
    let mut pragma = Zeroizing::new(String::with_capacity(
        PRAGMA_PREFIX.len() + hex.len() + PRAGMA_SUFFIX.len(),
    ));
    pragma.push_str(PRAGMA_PREFIX);
    pragma.push_str(&hex);
    pragma.push_str(PRAGMA_SUFFIX);
    connection
        .execute_batch(&pragma)
        .map_err(|error| StoreError::sqlite(&error))
}
