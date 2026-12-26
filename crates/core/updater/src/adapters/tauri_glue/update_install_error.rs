// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use tauri_plugin_updater::Error as PluginError;

use crate::domain::UpdaterError;

/// Why an accepted update was not downloaded or not installed. Its text is always one of the
/// updater, so the log gets no path and no text of the system.
#[derive(Debug, thiserror::Error)]
pub(crate) enum UpdateInstallError {
    /// The updater plugin refused it or could not install it.
    #[error(transparent)]
    Plugin(PluginInstallFailure),
    /// The artifact was not found or could not be fetched.
    #[error("the artifact could not be fetched")]
    Unavailable,
    /// The artifact differs from the verified manifest.
    #[error(transparent)]
    Refused(#[from] UpdaterError),
}

impl From<PluginError> for UpdateInstallError {
    fn from(error: PluginError) -> Self {
        Self::Plugin(PluginInstallFailure::of(&error))
    }
}

/// What the updater plugin failed at in an install. It keeps nothing of the plugin's error, which
/// can hold a path.
#[derive(Debug, Clone, Copy, thiserror::Error)]
pub(crate) enum PluginInstallFailure {
    /// The system refused a file or a folder.
    #[error("a file or a folder could not be read or written")]
    FileAccess,
    /// The install failed, and the app that it was replacing is not in its place.
    #[error("the previous app could not be put back")]
    PreviousAppNotRestored,
    /// The minisign signature is not well formed, not of the key or not of this version.
    #[error("the signature of the update was refused")]
    SignatureRefused,
    /// The artifact is not one that this platform installs.
    #[error("the file cannot be installed")]
    NotInstallable,
    /// Any other failure, those of one system alone included.
    #[error("the updater plugin failed for another reason")]
    Other,
}

impl PluginInstallFailure {
    /// The kind of `error`.
    fn of(error: &PluginError) -> Self {
        match error {
            PluginError::Io(_)
            | PluginError::TempDirNotFound
            | PluginError::TempDirNotOnSameMountPoint => Self::FileAccess,
            PluginError::PreviousAppNotRestored(_) => Self::PreviousAppNotRestored,
            PluginError::Minisign(_)
            | PluginError::Base64(_)
            | PluginError::SignatureUtf8(_)
            | PluginError::SignedVersionMismatch { .. }
            | PluginError::MissingSignedVersion => Self::SignatureRefused,
            PluginError::InvalidUpdaterFormat | PluginError::BinaryNotFoundInArchive => {
                Self::NotInstallable
            }
            _ => Self::Other,
        }
    }
}
