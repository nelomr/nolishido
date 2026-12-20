// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The dialog adapter of [`UpdatePrompt`]: "Install and restart" or "Later", through the dialog
//! plugin's blocking call, so it is only asked from a blocking thread.

use tauri::{AppHandle, Runtime};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

use crate::domain::ReleaseVersion;
use crate::ports::UpdatePrompt;

/// The dialog's title.
const TITLE: &str = "Update available";

/// The button that installs the update and restarts the app.
const INSTALL: &str = "Install and restart";

/// The button that declines the update until the next start.
const LATER: &str = "Later";

/// Asks the user through a native dialog of the app.
pub(crate) struct DialogUpdatePrompt<R: Runtime> {
    app: AppHandle<R>,
}

impl<R: Runtime> DialogUpdatePrompt<R> {
    /// The prompt shown by `app`.
    pub(crate) fn new(app: AppHandle<R>) -> Self {
        Self { app }
    }
}

impl<R: Runtime> UpdatePrompt for DialogUpdatePrompt<R> {
    fn confirm(&self, version: &ReleaseVersion, notes: Option<&str>) -> bool {
        self.app
            .dialog()
            .message(prompt_message(version, notes))
            .title(TITLE)
            .kind(MessageDialogKind::Info)
            .buttons(MessageDialogButtons::OkCancelCustom(
                INSTALL.to_owned(),
                LATER.to_owned(),
            ))
            .blocking_show()
    }
}

/// The dialog's message for `version` and its release `notes`.
fn prompt_message(version: &ReleaseVersion, notes: Option<&str>) -> String {
    match notes {
        Some(notes) => format!("Version {version} is available.\n\n{notes}"),
        None => format!("Version {version} is available."),
    }
}
