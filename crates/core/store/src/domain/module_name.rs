// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_vault::FileId;

use crate::StoreError;

/// The Windows reserved device names that match the file id pattern; refused on every OS so a name
/// valid on macOS never fails on Windows.
const WINDOWS_RESERVED_NAMES: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// The name of a persisting module; it names the module's store file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModuleName(FileId);

impl ModuleName {
    /// Builds a module name from `name`.
    ///
    /// # Errors
    ///
    /// [`StoreError::InvalidModuleName`] when `name` does not match `^[a-z][a-z0-9-]{0,31}$` or is a
    /// Windows reserved device name.
    pub fn new(name: &str) -> Result<Self, StoreError> {
        if WINDOWS_RESERVED_NAMES.contains(&name) {
            return Err(StoreError::InvalidModuleName);
        }
        FileId::new(name.to_owned())
            .map(Self)
            .map_err(|_| StoreError::InvalidModuleName)
    }

    /// The file id the module's store file and its file key are named by.
    pub(crate) fn into_file_id(self) -> FileId {
        self.0
    }
}
