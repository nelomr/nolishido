// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The update record on disk, in the app data directory.

use std::io;
use std::path::PathBuf;

use super::replaced_file::ReplacedFile;
use super::update_record_json::update_record_bytes;
use crate::domain::UpdateRecord;

/// The file of the update record at a path the glue resolves.
pub(crate) struct FileUpdateRecord {
    file: ReplacedFile,
}

impl FileUpdateRecord {
    /// The file of the update record at `path`.
    pub(crate) fn new(path: PathBuf) -> Self {
        Self {
            file: ReplacedFile::new(path),
        }
    }

    /// The record the file holds, `None` when there is no file or it is malformed, which is logged.
    ///
    /// # Errors
    ///
    /// The error of the system when the file cannot be read.
    pub(crate) fn read(&self) -> io::Result<Option<UpdateRecord>> {
        let Some(bytes) = self.file.read()? else {
            return Ok(None);
        };
        let record = UpdateRecord::parse(&bytes);
        if record.is_none() {
            log::warn!("update record ignored: it is malformed");
        }
        Ok(record)
    }

    /// Replaces the file with `record`; a file that cannot be written stays as it is, which is
    /// logged.
    pub(crate) fn replace(&self, record: &UpdateRecord) {
        let written =
            update_record_bytes(record).is_some_and(|bytes| self.file.replace(&bytes).is_ok());
        if !written {
            log::warn!("update record not written; it counts in memory until the app closes");
        }
    }
}
