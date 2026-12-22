// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use url::Url;

use super::{ReleaseVersion, UpdaterError, VerifiedUpdate};

#[cfg(test)]
mod tests;

/// Accepts what the updater plugin `offered`, a url and a version, when it matches the verified
/// `update`: the urls are equal (`Url` equality, on the canonical form both were parsed into) and
/// so are the versions.
///
/// # Errors
///
/// [`UpdaterError::UrlMismatch`] when the urls differ, then [`UpdaterError::VersionMismatch`] when
/// the offered version is another version or not a plain release version, or when nothing is
/// offered.
pub(crate) fn require_offer_match(
    update: &VerifiedUpdate,
    offered: Option<(&Url, &str)>,
) -> Result<(), UpdaterError> {
    let Some((offered_url, offered_version)) = offered else {
        return Err(UpdaterError::VersionMismatch);
    };
    if update.url() != offered_url {
        return Err(UpdaterError::UrlMismatch);
    }
    if ReleaseVersion::parse(offered_version).as_ref() != Some(update.version()) {
        return Err(UpdaterError::VersionMismatch);
    }
    Ok(())
}
