// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_updater::{ReleaseVersion, UpdatePrompt};

/// Accepts every verified update without showing anything.
pub(super) struct AcceptingPrompt;

impl UpdatePrompt for AcceptingPrompt {
    fn confirm(&self, _version: &ReleaseVersion, _notes: Option<&str>) -> bool {
        true
    }

    fn warn_unconfirmed(&self, days: u64) {
        log::info!("update prompt: no check confirmed in the last {days} days");
    }

    fn warn_not_installed(&self, version: &ReleaseVersion) {
        log::info!("update prompt: accepted update {version} not installed");
    }
}
