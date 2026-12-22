// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The offer after a verified check: ask the user, then download, check and install, and tell them
//! when what they accepted was not installed.

use std::collections::BTreeSet;
use std::sync::Arc;

use nolishido_trust::AwsLcSha256;
use tauri::async_runtime;

use super::update_installer::UpdateInstaller;
use super::user_notice::tell;
use crate::domain::{CheckedArtifact, ReleaseVersion, VerifiedUpdate, check_artifact};
use crate::ports::UpdatePrompt;

/// How an offer ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OfferOutcome {
    /// The user picked "Later", now or before.
    NotAccepted,
    /// The accepted update was installed.
    Installed,
    /// The accepted update was not downloaded, was refused or was not installed.
    NotInstalled,
}

/// Offers `update` as [`offer_update`] does and, when the user accepted it and it was not
/// installed, tells them once, without waiting for them to close the text. Call it only from a
/// blocking thread.
pub(super) fn offer_and_tell<I: UpdateInstaller + Sync>(
    update: &VerifiedUpdate,
    declined: &mut BTreeSet<ReleaseVersion>,
    prompt: &Arc<dyn UpdatePrompt + Send + Sync>,
    installer: &I,
) -> OfferOutcome {
    let offer = offer_update(update, declined, prompt.as_ref(), installer);
    let outcome = async_runtime::block_on(offer);
    if outcome == OfferOutcome::NotInstalled {
        let version = update.version().clone();
        tell(prompt, move |prompt| prompt.warn_not_installed(&version));
    }
    outcome
}

/// Offers `update` to the user through `prompt` unless its version is in `declined`; a declined
/// version joins `declined`, an accepted one is downloaded, checked against the manifest and
/// installed through `installer`. A failed download, check or install is logged.
pub(crate) fn offer_update<I: UpdateInstaller + Sync>(
    update: &VerifiedUpdate,
    declined: &mut BTreeSet<ReleaseVersion>,
    prompt: &(dyn UpdatePrompt + Sync),
    installer: &I,
) -> impl Future<Output = OfferOutcome> + Send {
    let offered = !declined.contains(update.version());
    let accepted = offered && prompt.confirm(update.version(), update.notes());
    if offered && !accepted {
        declined.insert(update.version().clone());
    }
    async move {
        if !accepted {
            OfferOutcome::NotAccepted
        } else if download_and_install(update, installer).await {
            OfferOutcome::Installed
        } else {
            OfferOutcome::NotInstalled
        }
    }
}

/// Downloads `update` through `installer`, checks it against the manifest and installs it;
/// `true` when it was installed.
async fn download_and_install<I: UpdateInstaller + Sync>(
    update: &VerifiedUpdate,
    installer: &I,
) -> bool {
    match installer.download(update).await {
        Ok(bytes) => check_artifact(update, bytes, &AwsLcSha256)
            .map_err(|error| log::warn!("update {} refused: {error}", update.version()))
            .is_ok_and(|artifact| installed(update, artifact, installer)),
        Err(error) => {
            log::warn!("update {} not downloaded: {error}", update.version());
            false
        }
    }
}

/// Installs `artifact` of `update` through `installer`; `true` when it was installed.
fn installed<I: UpdateInstaller + Sync>(
    update: &VerifiedUpdate,
    artifact: CheckedArtifact,
    installer: &I,
) -> bool {
    installer
        .install(artifact)
        .map_err(|error| log::warn!("update {} not installed: {error}", update.version()))
        .is_ok()
}
