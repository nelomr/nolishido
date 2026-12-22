// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The glue's seam over the download of an artifact and the updater plugin's install, so the
//! update offer runs with a recording fake in tests.

use tauri_plugin_updater::Update;

use super::super::limited_http_client::LimitedHttpClient;
use super::artifact_download::download_artifact;
use super::update_install_error::UpdateInstallError;
use crate::domain::{CheckedArtifact, VerifiedUpdate};

/// Downloads and installs one verified update.
pub(crate) trait UpdateInstaller {
    /// The bytes at the url of `update`, never more than its size; nothing else of them is checked.
    fn download(
        &self,
        update: &VerifiedUpdate,
    ) -> impl Future<Output = Result<Vec<u8>, UpdateInstallError>> + Send;

    /// Installs `artifact`, already checked against the verified manifest.
    fn install(&self, artifact: CheckedArtifact) -> Result<(), UpdateInstallError>;
}

/// Downloads with the updater's own limits and installs through the plugin, which first checks the
/// minisign signature of the artifact with the verified manifest's key.
pub(super) struct PluginInstaller {
    /// The plugin's update, built with the verified manifest's minisign key.
    pub(super) update: Update,
    /// The client of the artifact.
    pub(super) client: LimitedHttpClient,
}

impl UpdateInstaller for PluginInstaller {
    async fn download(&self, update: &VerifiedUpdate) -> Result<Vec<u8>, UpdateInstallError> {
        download_artifact(&self.client, update.url(), update.size()).await
    }

    fn install(&self, artifact: CheckedArtifact) -> Result<(), UpdateInstallError> {
        self.update
            .install(artifact.into_bytes())
            .map_err(|error| UpdateInstallError::Plugin(error.to_string()))
    }
}
