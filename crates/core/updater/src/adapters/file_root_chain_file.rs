// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The root chain file on disk, in the app data directory.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

use crate::domain::RootChainFileError;
use crate::ports::RootChainFile;

#[cfg(test)]
mod tests;

/// The chain file at a path the glue resolves; replaced through a temporary file plus a rename.
pub(crate) struct FileRootChainFile {
    path: PathBuf,
}

impl FileRootChainFile {
    /// The chain file at `path`.
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// The temporary file next to the chain file that a replacement is written to first.
    fn temporary_path(&self) -> PathBuf {
        let mut name = OsString::from(self.path.as_os_str());
        name.push(".tmp");
        PathBuf::from(name)
    }
}

impl RootChainFile for FileRootChainFile {
    fn read(&self) -> Result<Option<Vec<u8>>, RootChainFileError> {
        match fs::read(&self.path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(RootChainFileError),
        }
    }

    fn replace(&self, bytes: &[u8]) -> Result<(), RootChainFileError> {
        if let Some(directory) = self.path.parent() {
            fs::create_dir_all(directory).map_err(|_| RootChainFileError)?;
        }
        let temporary = self.temporary_path();
        let mut file = File::create(&temporary).map_err(|_| RootChainFileError)?;
        file.write_all(bytes).map_err(|_| RootChainFileError)?;
        file.sync_all().map_err(|_| RootChainFileError)?;
        fs::rename(&temporary, &self.path).map_err(|_| RootChainFileError)
    }
}
