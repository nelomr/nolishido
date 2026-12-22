// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One update check: the update response, from which the plugin selects the update; then the root
//! chain walk and the verification of the release manifest and the timestamp off the async runtime;
//! then the offer to the user and, if accepted, the download, the size and hash check and the
//! install through a second updater that checks the artifact signature with the verified manifest's
//! minisign key.

use std::collections::BTreeSet;
use std::sync::Arc;

use nolishido_trust::AwsLcSha256;
use tauri::{AppHandle, Runtime, async_runtime};
use tauri_plugin_updater::{Update, Updater, UpdaterExt};
use url::Url;

use super::super::limited_http_client::LimitedHttpClient;
use super::super::reqwest_release_source::ReqwestReleaseSource;
use super::super::{ReleaseCheck, verify_release};
use super::artifact_download::ARTIFACT_TIMES;
use super::glue_state::{ALGORITHMS, GlueState};
use super::root_chain_keeping::walk_and_keep;
use super::system_clock::SystemClock;
use super::update_check_error::UpdateCheckError;
use super::update_installer::PluginInstaller;
use super::update_offer::offer_update;
use super::update_response::{LATEST_PATH, update_response};
use crate::domain::{ReleaseLocation, ReleaseVersion, UpdaterError, VerifiedUpdate};
use crate::ports::ReleaseSource;

/// The timestamp's path under the release location.
const TIMESTAMP_PATH: &str = "app/timestamp.json";

/// What the updater plugin offered, with the running platform's target.
struct PluginOffer {
    response: serde_json::Value,
    version: String,
    url: Url,
    running_target: String,
}

/// Checks once; installs only a verified update the user accepts, then restarts on macOS (Windows
/// exits during the install).
pub(super) async fn check_once<R: Runtime>(
    app: &AppHandle<R>,
    state: &Arc<GlueState>,
    declined: &mut BTreeSet<ReleaseVersion>,
) -> Result<(), UpdateCheckError> {
    let running_target = tauri_plugin_updater::target().ok_or(UpdateCheckError::NoTarget)?;
    let endpoint = state
        .location
        .url(LATEST_PATH)
        .ok_or(UpdateCheckError::NoEndpoint)?;
    let location = state.location.clone();
    let fetched = async_runtime::spawn_blocking(move || fetched_response(location)).await??;
    let Some(offered) = plugin_updater(app, &endpoint, None)?.restore_update(fetched)? else {
        return Ok(());
    };
    let response = offered.raw_json.clone();
    let offer = PluginOffer {
        response: offered.raw_json,
        version: offered.version,
        url: offered.download_url,
        running_target,
    };
    let verifying = Arc::clone(state);
    let verified =
        async_runtime::spawn_blocking(move || verified_offer(&verifying, &offer)).await??;
    let pubkey = Some(verified.minisign_public_key());
    let Some(update) = plugin_updater(app, &endpoint, pubkey)?.restore_update(response)? else {
        return Ok(());
    };
    if offer_off_runtime(state, verified, update, declined).await? && cfg!(target_os = "macos") {
        app.restart();
    }
    Ok(())
}

/// The update response at `location`; call it only from a blocking thread, as the source requires.
fn fetched_response(location: ReleaseLocation) -> Result<serde_json::Value, UpdateCheckError> {
    let source =
        ReqwestReleaseSource::new(location).map_err(|_| UpdaterError::ReleaseUnavailable)?;
    update_response(&source)
}

/// An updater of the plugin for `endpoint`; with `pubkey` it checks the artifact signature with
/// that key, without it with the config's key.
fn plugin_updater<R: Runtime>(
    app: &AppHandle<R>,
    endpoint: &Url,
    pubkey: Option<&str>,
) -> Result<Updater, tauri_plugin_updater::Error> {
    let builder = app.updater_builder().endpoints(vec![endpoint.clone()])?;
    match pubkey {
        Some(key) => builder.pubkey(key),
        None => builder,
    }
    .build()
}

/// The verified update `offer` matches, after the root chain walk; the trust state stays locked
/// for the whole verification. The clock is read once first, and a reading before the Unix epoch
/// aborts the check.
fn verified_offer(
    state: &GlueState,
    offer: &PluginOffer,
) -> Result<VerifiedUpdate, UpdateCheckError> {
    let clock = SystemClock::read().ok_or(UpdateCheckError::ClockUnavailable)?;
    let source = ReqwestReleaseSource::new(state.location.clone())
        .map_err(|_| UpdaterError::ReleaseUnavailable)?;
    let mut trust = state
        .trust
        .lock()
        .map_err(|_| UpdateCheckError::TrustUnavailable)?;
    walk_and_keep(&mut trust, &source, &state.chain_file, ALGORITHMS)?;
    let timestamp = source
        .fetch(TIMESTAMP_PATH)
        .map_err(|_| UpdaterError::ReleaseUnavailable)?;
    let check = ReleaseCheck {
        response: &offer.response,
        offered_version: &offer.version,
        offered_url: &offer.url,
        timestamp: timestamp.as_deref(),
        running_target: &offer.running_target,
        running_version: &state.running_version,
    };
    let primary = trust.roots.primary();
    Ok(verify_release(
        primary,
        &check,
        ALGORITHMS,
        &AwsLcSha256,
        &clock,
    )?)
}

/// Offers `verified` on a blocking thread, as the prompt blocks; `true` when it was installed. The
/// client of the artifact is built first, so the user is not asked when it cannot be built.
async fn offer_off_runtime(
    state: &Arc<GlueState>,
    verified: VerifiedUpdate,
    update: Update,
    declined: &mut BTreeSet<ReleaseVersion>,
) -> Result<bool, UpdateCheckError> {
    let client =
        LimitedHttpClient::new(ARTIFACT_TIMES).map_err(|_| UpdaterError::ReleaseUnavailable)?;
    let plugin = PluginInstaller { update, client };
    let state = Arc::clone(state);
    let mut versions = std::mem::take(declined);
    let (versions, installed) = async_runtime::spawn_blocking(move || {
        let offer = offer_update(&verified, &mut versions, state.prompt.as_ref(), &plugin);
        let installed = async_runtime::block_on(offer);
        (versions, installed)
    })
    .await?;
    *declined = versions;
    Ok(installed)
}
