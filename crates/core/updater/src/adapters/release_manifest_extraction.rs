// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The release manifest envelope carried by the updater plugin's response.

use serde_json::Value;

use crate::domain::UpdaterError;

/// The member of the updater plugin's response that carries the release manifest envelope.
const RELEASE_MANIFEST_MEMBER: &str = "release_manifest";

/// The bytes of the release manifest envelope that `response` carries as its `release_manifest`
/// object, re-serialised: the signatures cover the payload bytes, which re-serialisation leaves
/// unchanged.
///
/// # Errors
///
/// [`UpdaterError::ManifestMissing`] when `response` carries no release manifest object: the member
/// is absent, `null`, a string or any other value that is not an object.
pub(super) fn release_manifest_envelope(response: &Value) -> Result<Vec<u8>, UpdaterError> {
    response
        .get(RELEASE_MANIFEST_MEMBER)
        .filter(|envelope| envelope.is_object())
        .and_then(|envelope| serde_json::to_vec(envelope).ok())
        .ok_or(UpdaterError::ManifestMissing)
}
