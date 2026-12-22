// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The download of an artifact, within its signed size and the time limits of an artifact.

use std::time::Duration;

use url::Url;

use super::super::limited_http_client::{FetchError, LimitedHttpClient, TimeLimits};
use super::update_install_error::UpdateInstallError;
use crate::domain::UpdaterError;

#[cfg(test)]
mod tests;

/// The longest an artifact may take: one hour in all, and 30 seconds without a byte.
pub(super) const ARTIFACT_TIMES: TimeLimits = TimeLimits {
    total: Duration::from_hours(1),
    stall: Duration::from_secs(30),
};

/// The bytes at `url`, never more than `size`.
///
/// # Errors
///
/// [`UpdateInstallError::Refused`] with the refusal of an artifact of another size when there are
/// more than `size` bytes, and [`UpdateInstallError::Unavailable`] when they are not found or
/// cannot be fetched.
pub(super) async fn download_artifact(
    client: &LimitedHttpClient,
    url: &Url,
    size: u64,
) -> Result<Vec<u8>, UpdateInstallError> {
    match client.get(url.clone(), size).await {
        Ok(Some(artifact)) => Ok(artifact),
        Err(FetchError::TooLong) => Err(UpdaterError::ArtifactSizeMismatch.into()),
        Ok(None) | Err(FetchError::Unavailable) => Err(UpdateInstallError::Unavailable),
    }
}
