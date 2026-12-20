// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The offer after a verified check: ask the user, then download, check and install.

use std::collections::BTreeSet;

use nolishido_trust::AwsLcSha256;

use super::update_installer::UpdateInstaller;
use crate::domain::{ReleaseVersion, VerifiedUpdate, check_artifact};
use crate::ports::UpdatePrompt;

/// Offers `update` to the user through `prompt` unless its version is in `declined`; a declined
/// version joins `declined`, an accepted one is downloaded, checked against the manifest and
/// installed through `installer`. Resolves to `true` when the update was installed; a failed
/// download, check or install is logged.
pub(crate) fn offer_update<I: UpdateInstaller + Sync>(
    update: &VerifiedUpdate,
    declined: &mut BTreeSet<ReleaseVersion>,
    prompt: &(dyn UpdatePrompt + Sync),
    installer: &I,
) -> impl Future<Output = bool> + Send {
    let offered = !declined.contains(update.version());
    let accepted = offered && prompt.confirm(update.version(), update.notes());
    if offered && !accepted {
        declined.insert(update.version().clone());
    }
    async move { accepted && download_and_install(update, installer).await }
}

/// Downloads `update` through `installer`, checks it against the manifest and installs it;
/// `true` when it was installed.
async fn download_and_install<I: UpdateInstaller + Sync>(
    update: &VerifiedUpdate,
    installer: &I,
) -> bool {
    match installer.download().await {
        Ok(bytes) => check_artifact(update, bytes, &AwsLcSha256)
            .map_err(|error| log::warn!("update {} refused: {error}", update.version()))
            .is_ok_and(|artifact| installer.install(artifact).is_ok()),
        Err(error) => {
            log::warn!("update {} not downloaded: {error}", update.version());
            false
        }
    }
}
