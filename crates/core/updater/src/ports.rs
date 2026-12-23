// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Ports the updater depends on besides trust's clock, digest and signature algorithms: the release
//! source, the root chain file and the update prompt. All are sync, so their fakes need no runtime.

use crate::domain::{ReleaseSourceError, ReleaseVersion, RootChainFileError};

/// The bytes published under the release location.
pub trait ReleaseSource {
    /// The bytes at `path` under the release location, `None` when not found.
    ///
    /// # Errors
    ///
    /// [`ReleaseSourceError`] for any other failure.
    fn fetch(&self, path: &str) -> Result<Option<Vec<u8>>, ReleaseSourceError>;
}

/// The private file that keeps the root envelopes accepted after the embedded root.
pub trait RootChainFile {
    /// The file's bytes, `None` when there is no file.
    ///
    /// # Errors
    ///
    /// [`RootChainFileError`] when the file cannot be read.
    fn read(&self) -> Result<Option<Vec<u8>>, RootChainFileError>;

    /// Replaces the file's bytes with `bytes`.
    ///
    /// # Errors
    ///
    /// [`RootChainFileError`] when the file cannot be written.
    fn replace(&self, bytes: &[u8]) -> Result<(), RootChainFileError>;
}

/// Asks the user whether to install a verified update, and tells them what needs no answer.
pub trait UpdatePrompt {
    /// `true` when the user accepts installing `version`, shown with its release `notes`. They are those of
    /// [`VerifiedUpdate::notes`](crate::VerifiedUpdate::notes): an invisible character is its code, such as
    /// `\u{202e}`.
    fn confirm(&self, version: &ReleaseVersion, notes: Option<&str>) -> bool;

    /// Tells the user that no check was confirmed in the last `days` days. It may block until the
    /// user closes it.
    fn warn_unconfirmed(&self, days: u64);

    /// Tells the user that `version`, which they accepted, was not installed. It may block until
    /// the user closes it.
    fn warn_not_installed(&self, version: &ReleaseVersion);
}
