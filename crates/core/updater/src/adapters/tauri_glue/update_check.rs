// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One update check: the plugin's own check, then the root chain walk and the verification of the
//! release manifest and the timestamp off the async runtime, then the offer to the user and, if
//! accepted, the download, the size and hash check and the install through a second updater that
//! checks the artifact signature with the verified manifest's minisign key.

use std::collections::BTreeSet;
use std::sync::Arc;

use nolishido_trust::AwsLcSha256;
use tauri::{AppHandle, Runtime, async_runtime};
use tauri_plugin_updater::{Update, Updater, UpdaterExt};
use url::Url;

use super::super::file_root_chain_file::FileRootChainFile;
use super::super::reqwest_release_source::ReqwestReleaseSource;
use super::super::root_chain_json::chain_file_bytes;
use super::super::{ReleaseCheck, verify_release, walk_root_chain};
use super::glue_state::{ALGORITHMS, GlueState, TrustState};
use super::system_clock::SystemClock;
use super::update_check_error::UpdateCheckError;
use super::update_offer::offer_update;
use crate::domain::{ReleaseVersion, UpdaterError, VerifiedUpdate};
use crate::ports::{ReleaseSource, RootChainFile};

/// The update response's path under the release location.
const LATEST_PATH: &str = "app/latest.json";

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
    let Some(offered) = plugin_updater(app, &endpoint, None)?.check().await? else {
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
    walk_and_keep(&mut trust, &source, &state.chain_file)?;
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

/// Walks the root chain from the newest trusted root and appends the rotated envelopes to the kept
/// chain; a chain file that cannot be written is logged and the rotation stays in memory.
fn walk_and_keep(
    trust: &mut TrustState,
    source: &dyn ReleaseSource,
    chain_file: &FileRootChainFile,
) -> Result<(), UpdaterError> {
    let (rotated, walked) = walk_root_chain(&mut trust.roots, source, ALGORITHMS, &AwsLcSha256);
    if !rotated.is_empty() {
        trust.chain.extend(rotated);
        let written =
            chain_file_bytes(&trust.chain).is_some_and(|bytes| chain_file.replace(&bytes).is_ok());
        if !written {
            log::warn!("root chain file not written; the rotated roots stay trusted in memory");
        }
    }
    walked
}

/// Offers `verified` on a blocking thread, as the prompt blocks; `true` when it was installed.
async fn offer_off_runtime(
    state: &Arc<GlueState>,
    verified: VerifiedUpdate,
    update: Update,
    declined: &mut BTreeSet<ReleaseVersion>,
) -> Result<bool, UpdateCheckError> {
    let state = Arc::clone(state);
    let mut versions = std::mem::take(declined);
    let (versions, installed) = async_runtime::spawn_blocking(move || {
        let offer = offer_update(&verified, &mut versions, state.prompt.as_ref(), &update);
        let installed = async_runtime::block_on(offer);
        (versions, installed)
    })
    .await?;
    *declined = versions;
    Ok(installed)
}
