// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The trust domain's subdirectory of the app data directory, which holds its store files.

use std::fs;
use std::path::{Path, PathBuf};

use nolishido_vault::TrustDomainId;

use crate::StoreError;

/// The subdirectory `<dir>/<domain>` that holds the store files of `domain`.
pub(crate) fn trust_domain_directory(dir: &Path, domain: &TrustDomainId) -> PathBuf {
    dir.join(domain.as_str())
}

/// Open stage 4: creates `domain_dir` when absent.
///
/// # Errors
///
/// [`StoreError::Io`] with the error kind alone when `domain_dir` cannot be created.
pub(crate) fn create_trust_domain_directory(domain_dir: &Path) -> Result<(), StoreError> {
    fs::create_dir_all(domain_dir).map_err(|error| StoreError::Io(error.kind()))
}
