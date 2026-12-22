// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The update response of a release location, read as JSON and not yet verified.

use super::update_check_error::UpdateCheckError;
use crate::domain::UpdaterError;
use crate::ports::ReleaseSource;

#[cfg(test)]
mod tests;

/// The update response's path under the release location.
pub(super) const LATEST_PATH: &str = "app/latest.json";

/// The update response that `source` gives, as JSON.
///
/// # Errors
///
/// [`UpdaterError::ReleaseUnavailable`] when it is not found or cannot be fetched, and
/// [`UpdateCheckError::ResponseMalformed`] when it is not JSON.
pub(super) fn update_response(
    source: &dyn ReleaseSource,
) -> Result<serde_json::Value, UpdateCheckError> {
    let response = source
        .fetch(LATEST_PATH)
        .map_err(|_| UpdaterError::ReleaseUnavailable)?
        .ok_or(UpdaterError::ReleaseUnavailable)?;
    serde_json::from_slice(&response).map_err(|_| UpdateCheckError::ResponseMalformed)
}
