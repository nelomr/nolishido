// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The store facade: it assembles the open stages and computes nothing itself.

use std::path::Path;

use log::debug;
use nolishido_vault::{FileId, TrustDomainId};

use crate::StoreError;
use crate::adapters::StoreConnection;
use crate::adapters::cipher_format_check::check_cipher_format;
use crate::adapters::cipher_format_record::record_missing_cipher_format;
use crate::adapters::connection_authorizer::install_authorizer;
use crate::adapters::files_exist_check::files_exist;
use crate::adapters::key_check::verify_key;
use crate::adapters::key_pragma::apply_key;
use crate::adapters::module_file_open::open_module_file;
use crate::adapters::room_to_give_back::let_new_file_give_room_back;
use crate::adapters::schema_migrations::apply_migrations;
use crate::adapters::trust_domain_directory::{
    create_trust_domain_directory, trust_domain_directory,
};
use crate::adapters::wal_journal::{ask_for_full_flush, use_wal_with_synchronous_full};
use crate::domain::{Migration, ModuleName};
use crate::ports::KeyProvider;

/// Opens module files.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct Store;

impl Store {
    /// Opens the encrypted file `<dir>/<domain>/<module>.db` with its file key from
    /// `key_provider` and applies `migrations` in order; `dir` is the app data directory.
    ///
    /// A file that this creates can give back the disk space of what is deleted from it, when its module
    /// asks with `PRAGMA incremental_vacuum`. The statement frees one page for each row that it steps, so
    /// it has to be read to its end; `execute_batch` steps once. The file itself shrinks at the next
    /// checkpoint.
    ///
    /// # Errors
    ///
    /// [`StoreError`] when the vault refuses the file key, the key is wrong, the cipher format
    /// version is not the engine's, the schema of the file is newer than `migrations`, a migration
    /// fails, or the directory or the engine fails. While another connection writes to the file, it can
    /// be [`StoreError::Sqlite`] with `ErrorCode::DatabaseBusy`: after some 5 seconds of waiting, or at
    /// once when the file is new. The open can be tried again.
    pub fn open(
        dir: &Path,
        module: ModuleName,
        migrations: &'static [Migration],
        key_provider: &dyn KeyProvider,
        domain: &TrustDomainId,
    ) -> Result<StoreConnection, StoreError> {
        let file = module.into_file_id();
        Self::open_stages(dir, &file, migrations, key_provider, domain).inspect_err(|error| {
            debug!("open refused: module {}: {error}", file.as_str());
        })
    }

    /// The open stages in order, for the module file `file`.
    fn open_stages(
        dir: &Path,
        file: &FileId,
        migrations: &'static [Migration],
        key_provider: &dyn KeyProvider,
        domain: &TrustDomainId,
    ) -> Result<StoreConnection, StoreError> {
        let domain_dir = trust_domain_directory(dir, domain);
        let existing = files_exist(&domain_dir)?;
        let file_key = key_provider.file_key(domain, file, existing)?;
        let format_record = check_cipher_format(key_provider, domain, file)?;
        create_trust_domain_directory(&domain_dir)?;
        let mut connection = open_module_file(&domain_dir, file)?;
        debug!("module file opened: module {}", file.as_str());
        apply_key(&connection, &file_key)?;
        ask_for_full_flush(&connection)?;
        verify_key(&connection)?;
        let_new_file_give_room_back(&connection)?;
        use_wal_with_synchronous_full(&connection)?;
        record_missing_cipher_format(key_provider, domain, file, format_record)?;
        install_authorizer(&mut connection)?;
        apply_migrations(&mut connection, migrations)?;
        Ok(StoreConnection::new(connection))
    }
}
