// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use url::Url;

use super::{ReleaseTarget, ReleaseVersion, UpdaterError};

/// Accepts the updater plugin's offer of `offered_version` at `offered_url` when it matches the
/// verified manifest: the url equals the running target's url (`Url` equality, on the canonical
/// form both were parsed into) and the version equals the manifest version `manifest_version`.
///
/// # Errors
///
/// [`UpdaterError::UrlMismatch`] when the urls differ, then [`UpdaterError::VersionMismatch`] when
/// the offered version is another version or not a plain release version.
pub(crate) fn require_offer_match(
    target: &ReleaseTarget,
    manifest_version: &ReleaseVersion,
    offered_url: &Url,
    offered_version: &str,
) -> Result<(), UpdaterError> {
    if target.url() != offered_url {
        return Err(UpdaterError::UrlMismatch);
    }
    if ReleaseVersion::parse(offered_version).as_ref() != Some(manifest_version) {
        return Err(UpdaterError::VersionMismatch);
    }
    Ok(())
}
