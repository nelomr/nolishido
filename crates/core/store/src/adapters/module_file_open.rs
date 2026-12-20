// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Open stage 5: opens the module's store file, created when absent.

use std::path::Path;

use nolishido_vault::FileId;
use rusqlite::Connection;

use crate::StoreError;

/// Opens `<domain_dir>/<file>.db`; no statement runs on it yet, so the key pragma comes first.
///
/// # Errors
///
/// [`StoreError::Sqlite`] with the engine's error code alone when the file cannot be opened.
pub(crate) fn open_module_file(domain_dir: &Path, file: &FileId) -> Result<Connection, StoreError> {
    let path = domain_dir.join(format!("{}.db", file.as_str()));
    Connection::open(path).map_err(|error| StoreError::sqlite(&error))
}
