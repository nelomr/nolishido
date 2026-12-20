// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The glue's seam over the updater plugin's download and install, so the update offer runs with a
//! recording fake in tests.

use tauri_plugin_updater::Update;

use super::update_install_error::UpdateInstallError;
use crate::domain::CheckedArtifact;

/// Downloads and installs one update the plugin offered.
pub(crate) trait UpdateInstaller {
    /// The update's artifact bytes; the plugin checks their minisign signature with the verified
    /// manifest's key before returning them.
    fn download(&self) -> impl Future<Output = Result<Vec<u8>, UpdateInstallError>> + Send;

    /// Installs `artifact`, already checked against the verified manifest.
    fn install(&self, artifact: CheckedArtifact) -> Result<(), UpdateInstallError>;
}

impl UpdateInstaller for Update {
    async fn download(&self) -> Result<Vec<u8>, UpdateInstallError> {
        Update::download(self, |_, _| {}, || {})
            .await
            .map_err(|error| UpdateInstallError(error.to_string()))
    }

    fn install(&self, artifact: CheckedArtifact) -> Result<(), UpdateInstallError> {
        Update::install(self, artifact.into_bytes())
            .map_err(|error| UpdateInstallError(error.to_string()))
    }
}
