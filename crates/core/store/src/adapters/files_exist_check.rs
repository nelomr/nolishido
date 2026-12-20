// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Open stage 1: whether the trust domain already has store files.

use std::fs;
use std::io;
use std::path::Path;

use nolishido_vault::FilesExist;

use crate::StoreError;

/// The extension of a store file; `-wal`/`-shm` files never exist without their `.db`.
const STORE_FILE_EXTENSION: &str = "db";

/// `Yes` when any `*.db` exists in `domain_dir`, otherwise `No`; an absent `domain_dir` is `No`.
///
/// # Errors
///
/// [`StoreError::Io`] with the error kind alone when `domain_dir` cannot be listed.
pub(crate) fn files_exist(domain_dir: &Path) -> Result<FilesExist, StoreError> {
    let entries = match fs::read_dir(domain_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(FilesExist::No),
        Err(error) => return Err(StoreError::Io(error.kind())),
    };
    for entry in entries {
        let path = entry.map_err(|error| StoreError::Io(error.kind()))?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == STORE_FILE_EXTENSION)
        {
            return Ok(FilesExist::Yes);
        }
    }
    Ok(FilesExist::No)
}
