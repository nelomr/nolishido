// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{ReleaseManifest, ReleaseTarget, TargetKey, UpdaterError};

/// The target of `manifest` listed under the running platform's key `running_target`, as the
/// updater plugin names it.
///
/// # Errors
///
/// [`UpdaterError::TargetMissing`] when the manifest lists no target under that key, including a
/// running target that is not a well-formed target key (no manifest can list it).
pub(crate) fn running_target<'a>(
    manifest: &'a ReleaseManifest,
    running_target: &str,
) -> Result<&'a ReleaseTarget, UpdaterError> {
    TargetKey::parse(running_target)
        .and_then(|key| manifest.target(&key))
        .ok_or(UpdaterError::TargetMissing)
}
