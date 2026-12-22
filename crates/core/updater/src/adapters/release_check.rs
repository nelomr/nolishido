// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The inputs of one release check, borrowed from the release location, the newest release verified
/// so far and the running app.
#[derive(Debug)]
pub struct ReleaseCheck<'a> {
    /// The update response, as JSON.
    pub response: &'a serde_json::Value,
    /// The bytes of the timestamp, `None` when not found.
    pub timestamp: Option<&'a [u8]>,
    /// The release manifest envelope of the newest release verified so far, `None` when there is
    /// none.
    pub kept_manifest: Option<&'a [u8]>,
    /// The running platform's target key, as the updater plugin names it.
    pub running_target: &'a str,
    /// The running app version.
    pub running_version: &'a str,
}
