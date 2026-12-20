// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The names a directory holds, for asserting which files and subdirectories exist.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

/// The name of every entry directly inside `dir`, files and subdirectories alike.
pub fn entry_names(dir: &Path) -> io::Result<BTreeSet<String>> {
    fs::read_dir(dir)?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect()
}
