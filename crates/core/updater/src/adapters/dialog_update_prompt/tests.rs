// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The message that offers an update, and the words of the texts that only tell.

use super::{
    NOT_INSTALLED_TITLE, UNCONFIRMED_TITLE, not_installed_message, prompt_message,
    unconfirmed_message,
};
use crate::domain::ReleaseVersion;

#[test]
fn offer_names_the_app_and_tells_the_restart() {
    let version = ReleaseVersion::parse("0.5.0").expect("a release version");

    assert_eq!(
        (
            prompt_message("Example", &version, Some("Fixes the tray menu.")).as_str(),
            prompt_message("Example", &version, None).as_str()
        ),
        (
            "Example 0.5.0. The app restarts when the download ends.\n\nFixes the tray menu.",
            "Example 0.5.0. The app restarts when the download ends."
        ),
        "the offer must name the app and the version and tell the restart, before any notes"
    );
}

#[test]
fn notice_names_the_app_and_the_days() {
    assert_eq!(
        (
            UNCONFIRMED_TITLE,
            unconfirmed_message("Example", 20).as_str()
        ),
        (
            "Updates could not be checked",
            "No check for updates has succeeded in the last 20 days. Check your internet connection \
             and the date of this computer. If both are right, get the latest version of Example \
             from the site where you downloaded it."
        ),
        "the text must name the app and the days, and say what to do"
    );
}

#[test]
fn text_of_a_failed_install_names_the_app_and_the_version() {
    let version = ReleaseVersion::parse("0.5.0").expect("a release version");

    assert_eq!(
        (
            NOT_INSTALLED_TITLE,
            not_installed_message("Example", &version).as_str()
        ),
        (
            "The update was not installed",
            "The app will offer Example 0.5.0 again. If this happens again, get the latest version \
             from the site where you downloaded the app."
        ),
        "the text must name the app and the version, and say what to do"
    );
}
