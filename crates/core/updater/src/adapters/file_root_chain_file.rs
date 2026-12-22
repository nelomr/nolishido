// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The root chain file on disk, in the app data directory.

use std::path::PathBuf;

use super::replaced_file::ReplacedFile;
use crate::domain::RootChainFileError;
use crate::ports::RootChainFile;

#[cfg(test)]
mod tests;

/// The chain file at a path the glue resolves.
pub(crate) struct FileRootChainFile {
    file: ReplacedFile,
}

impl FileRootChainFile {
    /// The chain file at `path`.
    pub(crate) fn new(path: PathBuf) -> Self {
        Self {
            file: ReplacedFile::new(path),
        }
    }
}

impl RootChainFile for FileRootChainFile {
    fn read(&self) -> Result<Option<Vec<u8>>, RootChainFileError> {
        self.file.read().map_err(|_| RootChainFileError)
    }

    fn replace(&self, bytes: &[u8]) -> Result<(), RootChainFileError> {
        self.file.replace(bytes).map_err(|_| RootChainFileError)
    }
}
