// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The texts of the tray menu.

use super::menu_text;

#[test]
fn items_of_the_tray_menu() {
    // The menu draws `&&` as one `&`; a single one marks a mnemonic and is not drawn.
    assert_eq!(
        (
            menu_text("Show", "Salt & Light").as_str(),
            menu_text("Quit", "Salt & Light").as_str()
        ),
        ("Show Salt && Light", "Quit Salt && Light"),
        "each item must say what it does to the app, and draw its whole name"
    );
}
