// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One check: the root chain walk, the update response, the timestamp and the verification of the
//! release; then the update that the plugin selects from the response, matched with the manifest.
//! It needs no app, no window and no plugin. The update record says since when no check is
//! confirmed and keeps the newest release verified.

use nolishido_trust::{AwsLcSha256, Clock, SignatureAlgorithm, Timestamp};
use serde_json::Value;
use url::Url;

use super::super::{ReleaseCheck, verify_release};
use super::glue_state::{KeptFiles, TrustState};
use super::root_chain_keeping::walk_and_keep;
use super::update_check_error::UpdateCheckError;
use super::update_response::update_response;
use crate::domain::{
    UpdateRecord, UpdaterError, VerifiedRelease, VerifiedUpdate, require_offer_match,
};
use crate::ports::ReleaseSource;

#[cfg(test)]
mod tests;

/// The timestamp's path under the release location.
const TIMESTAMP_PATH: &str = "app/timestamp.json";

/// What one check reads: the release location, the algorithms, the clock and the running app.
pub(super) struct CheckInputs<'a> {
    pub(super) source: &'a dyn ReleaseSource,
    pub(super) algorithms: &'a [&'a dyn SignatureAlgorithm],
    pub(super) clock: &'a dyn Clock,
    pub(super) running_target: &'a str,
    pub(super) running_version: &'a str,
}

/// What the plugin selected from the update response: its url, its version and `update`, the
/// plugin's own type.
pub(super) struct SelectedUpdate<U> {
    pub(super) url: Url,
    pub(super) version: String,
    pub(super) update: U,
}

/// Begins the count of the time without a confirmed check at `now`, when there is no update record.
/// The new record is written at once, but not over a file that could not be read.
pub(super) fn begin_count(trust: &mut TrustState, files: &KeptFiles, now: Timestamp) {
    if trust.record.is_some() {
        return;
    }
    let begun = UpdateRecord::new(now, None);
    if !trust.record_unreadable {
        files.record.replace(&begun);
    }
    trust.record = Some(begun);
}

/// One check. `Ok` is confirmed, with the update to offer if there is one. `select` gives what the
/// plugin selects from the update response for a verified update.
///
/// # Errors
///
/// [`UpdateCheckError`] when the check fails; the roots rotated before stay trusted and kept.
pub(super) fn confirm_release<U>(
    trust: &mut TrustState,
    files: &KeptFiles,
    inputs: &CheckInputs<'_>,
    select: impl FnOnce(Value, &VerifiedUpdate) -> Result<Option<SelectedUpdate<U>>, UpdateCheckError>,
) -> Result<Option<(VerifiedUpdate, U)>, UpdateCheckError> {
    walk_and_keep(trust, inputs.source, &files.chain, inputs.algorithms)?;
    let response = update_response(inputs.source)?;
    let release = verified_release(trust, inputs, &response)?;
    let manifest = release.manifest_envelope().to_vec();
    keep_record(trust, files, |record| record.with_manifest(manifest));
    let offered = matched_update(release, response, select)?;
    keep_record(trust, files, |record| record.confirmed(inputs.clock.now()));
    Ok(offered)
}

/// Makes the update record of `trust` the one that `change` gives from it, written to its file when
/// it is another one.
fn keep_record(
    trust: &mut TrustState,
    files: &KeptFiles,
    change: impl FnOnce(&UpdateRecord) -> UpdateRecord,
) {
    let changed = trust.record.as_ref().map(change);
    if let Some(record) = changed.filter(|changed| trust.record.as_ref() != Some(changed)) {
        files.record.replace(&record);
        trust.record = Some(record);
    }
}

/// The release that `response` carries, verified with the served timestamp against the trusted
/// primary root.
fn verified_release(
    trust: &TrustState,
    inputs: &CheckInputs<'_>,
    response: &Value,
) -> Result<VerifiedRelease, UpdateCheckError> {
    let timestamp = inputs
        .source
        .fetch(TIMESTAMP_PATH)
        .map_err(|_| UpdaterError::ReleaseUnavailable)?;
    let check = ReleaseCheck {
        response,
        timestamp: timestamp.as_deref(),
        kept_manifest: trust
            .record
            .as_ref()
            .and_then(UpdateRecord::release_manifest),
        running_target: inputs.running_target,
        running_version: inputs.running_version,
    };
    Ok(verify_release(
        trust.roots.primary(),
        &check,
        inputs.algorithms,
        &AwsLcSha256,
        inputs.clock,
    )?)
}

/// The update of `release` with what `select` gives for it from `response`, `None` when the release
/// is not newer or has no target for the running platform: then `select` is not called.
///
/// # Errors
///
/// The error of `select`, and the refusal of what it gives when it does not match the release.
fn matched_update<U>(
    release: VerifiedRelease,
    response: Value,
    select: impl FnOnce(Value, &VerifiedUpdate) -> Result<Option<SelectedUpdate<U>>, UpdateCheckError>,
) -> Result<Option<(VerifiedUpdate, U)>, UpdateCheckError> {
    let verified = match release.into_update() {
        Ok(verified) => verified,
        Err(UpdaterError::NotNewer) => return Ok(None),
        Err(UpdaterError::TargetMissing) => {
            log::warn!("no update offered: the release has no target for the running platform");
            return Ok(None);
        }
        Err(error) => return Err(error.into()),
    };
    let selected = select(response, &verified)?;
    let offered = selected
        .as_ref()
        .map(|selected| (&selected.url, selected.version.as_str()));
    require_offer_match(&verified, offered)?;
    Ok(selected.map(|selected| (verified, selected.update)))
}
