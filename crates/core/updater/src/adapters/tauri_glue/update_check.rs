// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One update check in the app: on a blocking thread, the check that confirms the release, with the
//! plugin selecting the update from the update response with the verified manifest's minisign key;
//! then the offer to the user and, if accepted, the download, the size and hash check and the
//! install, which checks the artifact signature with that key.

use std::collections::BTreeSet;
use std::sync::Arc;

use nolishido_trust::Clock as _;
use tauri::{AppHandle, Runtime, async_runtime};
use tauri_plugin_updater::{Update, UpdaterExt};

use super::super::limited_http_client::LimitedHttpClient;
use super::super::reqwest_release_source::ReqwestReleaseSource;
use super::artifact_download::ARTIFACT_TIMES;
use super::glue_state::{ALGORITHMS, GlueState};
use super::release_confirmation::{CheckInputs, SelectedUpdate, begin_count, confirm_release};
use super::system_clock::SystemClock;
use super::update_check_error::UpdateCheckError;
use super::update_installer::PluginInstaller;
use super::update_offer::{OfferOutcome, offer_and_tell};
use super::update_response::LATEST_PATH;
use crate::domain::{ReleaseLocation, ReleaseVersion, UpdaterError, VerifiedUpdate};

/// Checks once, `Ok` when the check is confirmed; then offers the verified update, if there is one.
/// What fails in the offer is logged and does not undo the confirmation.
pub(super) async fn check_once<R: Runtime>(
    app: &AppHandle<R>,
    state: &Arc<GlueState>,
    declined: &mut BTreeSet<ReleaseVersion>,
) -> Result<(), UpdateCheckError> {
    let running_target = tauri_plugin_updater::target().ok_or(UpdateCheckError::NoTarget)?;
    let checked_app = app.clone();
    let checked_state = Arc::clone(state);
    let offered = async_runtime::spawn_blocking(move || {
        checked(&checked_app, &checked_state, &running_target)
    })
    .await??;
    if let Some((verified, update)) = offered
        && let Err(error) = offer_off_runtime(app, state, verified, update, declined).await
    {
        log::warn!("update not offered: {error}");
    }
    Ok(())
}

/// One check of the release location of `state`, with the update to offer if there is one; call it
/// only from a blocking thread, as the source requires. The clock is read once first, and a reading
/// before the Unix epoch ends the check; the trust state stays locked for the whole check.
fn checked<R: Runtime>(
    app: &AppHandle<R>,
    state: &GlueState,
    running_target: &str,
) -> Result<Option<(VerifiedUpdate, Update)>, UpdateCheckError> {
    let clock = SystemClock::read().ok_or(UpdateCheckError::ClockUnavailable)?;
    let mut trust = state
        .trust
        .lock()
        .map_err(|_| UpdateCheckError::TrustUnavailable)?;
    begin_count(&mut trust, &state.files, clock.now());
    let source = ReqwestReleaseSource::new(state.location.clone())
        .map_err(|_| UpdaterError::ReleaseUnavailable)?;
    let inputs = CheckInputs {
        source: &source,
        algorithms: ALGORITHMS,
        clock: &clock,
        running_target,
        running_version: &state.running_version,
    };
    confirm_release(&mut trust, &state.files, &inputs, |response, verified| {
        selected_update(app, &state.location, response, verified)
    })
}

/// What the plugin selects from `response`, `None` when it sees nothing newer; its updater checks
/// the artifact signature with the minisign key of `verified`.
fn selected_update<R: Runtime>(
    app: &AppHandle<R>,
    location: &ReleaseLocation,
    response: serde_json::Value,
    verified: &VerifiedUpdate,
) -> Result<Option<SelectedUpdate<Update>>, UpdateCheckError> {
    let endpoint = location
        .url(LATEST_PATH)
        .ok_or(UpdateCheckError::NoEndpoint)?;
    let updater = app
        .updater_builder()
        .endpoints(vec![endpoint])?
        .pubkey(verified.minisign_public_key())
        .build()?;
    let selected = updater.restore_update(response)?;
    Ok(selected.map(|update| SelectedUpdate {
        url: update.download_url.clone(),
        version: update.version.clone(),
        update,
    }))
}

/// Offers `verified` on a blocking thread, as the prompt blocks; once it is installed, restarts on
/// macOS (Windows exits during the install). The client of the artifact is built first, so the user
/// is not asked when it cannot be built.
async fn offer_off_runtime<R: Runtime>(
    app: &AppHandle<R>,
    state: &Arc<GlueState>,
    verified: VerifiedUpdate,
    update: Update,
    declined: &mut BTreeSet<ReleaseVersion>,
) -> Result<(), UpdateCheckError> {
    let client =
        LimitedHttpClient::new(ARTIFACT_TIMES).map_err(|_| UpdaterError::ReleaseUnavailable)?;
    let plugin = PluginInstaller { update, client };
    let state = Arc::clone(state);
    let mut versions = std::mem::take(declined);
    let (versions, outcome) = async_runtime::spawn_blocking(move || {
        let outcome = offer_and_tell(&verified, &mut versions, &state.prompt, &plugin);
        (versions, outcome)
    })
    .await?;
    *declined = versions;
    if outcome == OfferOutcome::Installed && cfg!(target_os = "macos") {
        app.restart();
    }
    Ok(())
}
