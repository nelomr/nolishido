// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{ReleaseVersion, UpdaterError};

/// Accepts the release manifest version `manifest_version` when it is strictly newer than the
/// running app version `running_version`.
///
/// # Errors
///
/// [`UpdaterError::NotNewer`] when the manifest version is lower than or equal to the running
/// version, or when the running version is not a plain release version (it does not parse or
/// carries a pre-release suffix).
pub(crate) fn require_newer(
    manifest_version: &ReleaseVersion,
    running_version: &str,
) -> Result<(), UpdaterError> {
    let running = ReleaseVersion::parse(running_version).ok_or(UpdaterError::NotNewer)?;
    if *manifest_version > running {
        Ok(())
    } else {
        Err(UpdaterError::NotNewer)
    }
}

/// Refuses `version` below the higher of `kept` and `running_version`, the latter only when it is a
/// plain version.
///
/// # Errors
///
/// [`UpdaterError::Rollback`] when `version` is lower than either.
pub(crate) fn require_not_older(
    version: &ReleaseVersion,
    kept: Option<&ReleaseVersion>,
    running_version: &str,
) -> Result<(), UpdaterError> {
    let running = ReleaseVersion::parse(running_version);
    let floor = kept.max(running.as_ref());
    if floor.is_some_and(|floor| version < floor) {
        Err(UpdaterError::Rollback)
    } else {
        Ok(())
    }
}
