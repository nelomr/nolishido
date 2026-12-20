// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The updater plugin could not download or install an update, with the plugin's reason.
#[derive(Debug, thiserror::Error)]
#[error("update download or install failed: {0}")]
pub(crate) struct UpdateInstallError(pub(crate) String);
