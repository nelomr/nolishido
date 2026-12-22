// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use crate::domain::ReleaseLocation;
use crate::ports::UpdatePrompt;

/// The app's configuration of the updater glue plugin. The glue reads the running version from the
/// app's package info and keeps `root-chain.json` and `update-record.json` in the app data
/// directory.
pub struct UpdaterConfig {
    /// Where the releases are published, built by the app from its one constant.
    pub release_location: ReleaseLocation,
    /// The embedded root envelope, the floor of the trust chain.
    pub embedded_root: Vec<u8>,
    /// How the user is asked and told; `None` asks through the app's native dialog.
    pub prompt: Option<Box<dyn UpdatePrompt + Send + Sync>>,
}
