// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use crate::domain::UpdaterError;

/// Why an accepted update was not downloaded or not installed.
#[derive(Debug, thiserror::Error)]
pub(crate) enum UpdateInstallError {
    /// The updater plugin refused or could not install it, with the plugin's reason.
    #[error("the updater plugin refused it: {0}")]
    Plugin(String),
    /// The artifact was not found or could not be fetched.
    #[error("the artifact could not be fetched")]
    Unavailable,
    /// The artifact differs from the verified manifest.
    #[error(transparent)]
    Refused(#[from] UpdaterError),
}
