// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_vault::VaultError;
use rusqlite::ErrorCode;

/// Why the store refuses to open a module file. No variant holds key bytes, SQL text or a path.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum StoreError {
    /// The module name does not match its pattern or is a Windows reserved device name.
    #[error("the module name is not valid")]
    InvalidModuleName,
    /// The vault refused to give the file key or to read or record the cipher format version.
    #[error(transparent)]
    Vault(#[from] VaultError),
    /// The engine answered `SQLITE_NOTADB`: the key is wrong or the file is not a database.
    #[error("the key is wrong or the file is not a database")]
    WrongKey,
    /// The cipher format version recorded for the file is not the engine's.
    #[error("the cipher format version recorded for the file is not the engine's")]
    UnsupportedCipherFormat,
    /// The database engine failed; only its error code is kept.
    #[error("the database engine failed with {0:?}")]
    Sqlite(ErrorCode),
    /// A migration step failed and was rolled back; only its position (1-based) is kept.
    #[error("migration {position} failed")]
    #[non_exhaustive]
    Migration {
        /// The failed migration's position in the module's list.
        position: u32,
    },
    /// The file's schema version is above the number of migrations the module has.
    #[error("the file's schema is newer than the module's migrations")]
    NewerSchema,
    /// The trust domain's directory could not be listed or created; only the error kind is kept.
    #[error("the trust domain's directory could not be listed or created: {0}")]
    Io(std::io::ErrorKind),
}

impl StoreError {
    /// The engine's error code of `error`, `ErrorCode::Unknown` when it carries none.
    pub(crate) fn sqlite(error: &rusqlite::Error) -> Self {
        Self::Sqlite(error.sqlite_error_code().unwrap_or(ErrorCode::Unknown))
    }
}
