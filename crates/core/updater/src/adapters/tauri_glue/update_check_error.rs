// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use crate::domain::UpdaterError;

/// Why one update check offered nothing; it is logged and the next check runs as usual.
#[derive(Debug, thiserror::Error)]
pub(super) enum UpdateCheckError {
    /// The updater plugin could not build the update from the update response.
    #[error(transparent)]
    Plugin(#[from] tauri_plugin_updater::Error),
    /// The update was refused.
    #[error(transparent)]
    Refused(#[from] UpdaterError),
    /// A blocking step of the check did not finish.
    #[error(transparent)]
    Task(#[from] tauri::Error),
    /// The update response is not JSON.
    #[error("the update response is not JSON")]
    ResponseMalformed,
    /// The running platform has no updater target.
    #[error("the running platform has no updater target")]
    NoTarget,
    /// The release location has no url for the update response.
    #[error("the release location has no url for the update response")]
    NoEndpoint,
    /// The system clock reads before the Unix epoch, so no expiry can be judged.
    #[error("the system clock reads before the Unix epoch")]
    ClockUnavailable,
    /// The trust state was poisoned by an earlier check that panicked.
    #[error("the trust state is unavailable")]
    TrustUnavailable,
}
