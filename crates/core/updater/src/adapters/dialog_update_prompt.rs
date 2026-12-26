// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The dialog adapter of [`UpdatePrompt`]: "Install and restart" or "Later", and the texts that
//! only tell, through the dialog plugin's blocking call, so it is only used from a blocking thread.

use tauri::{AppHandle, Runtime};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

use crate::domain::ReleaseVersion;
use crate::ports::UpdatePrompt;

#[cfg(test)]
mod tests;

/// The dialog's title.
const TITLE: &str = "Update available";

/// The button that installs the update and restarts the app.
const INSTALL: &str = "Install and restart";

/// The button that declines the update until the next start.
const LATER: &str = "Later";

/// The title of the text that no check was confirmed.
const UNCONFIRMED_TITLE: &str = "Updates could not be checked";

/// The title of the text that an accepted update was not installed.
const NOT_INSTALLED_TITLE: &str = "The update was not installed";

/// Asks the user through a native dialog of the app.
pub(crate) struct DialogUpdatePrompt<R: Runtime> {
    app: AppHandle<R>,
}

impl<R: Runtime> DialogUpdatePrompt<R> {
    /// The prompt shown by `app`.
    pub(crate) fn new(app: AppHandle<R>) -> Self {
        Self { app }
    }

    /// Shows `message` under `title` with one button, and waits until the user closes it.
    fn warn(&self, title: &str, message: String) {
        self.app
            .dialog()
            .message(message)
            .title(title)
            .kind(MessageDialogKind::Warning)
            .buttons(MessageDialogButtons::Ok)
            .blocking_show();
    }
}

impl<R: Runtime> UpdatePrompt for DialogUpdatePrompt<R> {
    fn confirm(&self, version: &ReleaseVersion, notes: Option<&str>) -> bool {
        self.app
            .dialog()
            .message(prompt_message(
                &self.app.package_info().name,
                version,
                notes,
            ))
            .title(TITLE)
            .kind(MessageDialogKind::Info)
            .buttons(MessageDialogButtons::OkCancelCustom(
                INSTALL.to_owned(),
                LATER.to_owned(),
            ))
            .blocking_show()
    }

    fn warn_unconfirmed(&self, days: u64) {
        let message = unconfirmed_message(&self.app.package_info().name, days);
        self.warn(UNCONFIRMED_TITLE, message);
    }

    fn warn_not_installed(&self, version: &ReleaseVersion) {
        let message = not_installed_message(&self.app.package_info().name, version);
        self.warn(NOT_INSTALLED_TITLE, message);
    }
}

/// The text that no check for updates of `app` was confirmed in the last `days` days.
fn unconfirmed_message(app: &str, days: u64) -> String {
    format!(
        "No check for updates has succeeded in the last {days} days. Check your internet connection \
         and the date of this computer. If both are right, get the latest version of {app} from the \
         site where you downloaded it."
    )
}

/// The dialog's message for `version` and its release `notes`.
fn prompt_message(app: &str, version: &ReleaseVersion, notes: Option<&str>) -> String {
    let offer = format!("{app} {version}. The app restarts when the download ends.");
    match notes {
        Some(notes) => format!("{offer}\n\n{notes}"),
        None => offer,
    }
}

/// The text that `version` of `app`, which the user accepted, was not installed.
fn not_installed_message(app: &str, version: &ReleaseVersion) -> String {
    format!(
        "The app will offer {app} {version} again. If this happens again, get the latest version \
         from the site where you downloaded the app."
    )
}
