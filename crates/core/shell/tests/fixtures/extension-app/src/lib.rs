// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Fixture app for the shell extension tests: one plugin, one managed state, one tray icon set.

use nolishido_shell::ShellExtension;
use nolishido_shell::tray_icons::{StateIcons, TrayIcons};
use tauri_plugin_fixture::FixtureState;

const ICON: StateIcons = StateIcons {
    idle: include_bytes!("../icons/32x32.png"),
    thinking: include_bytes!("../icons/32x32.png"),
    success: include_bytes!("../icons/32x32.png"),
    warning: include_bytes!("../icons/32x32.png"),
    error: include_bytes!("../icons/32x32.png"),
    awaiting_signature: include_bytes!("../icons/32x32.png"),
};

/// The fixture app's tray icon set: one icon for every state and variant.
pub const FIXTURE_TRAY_ICONS: TrayIcons = TrayIcons {
    template: ICON,
    contrast: ICON,
};

/// Registers the fixture plugin and its managed state on the shell extension.
#[must_use]
pub fn extend<R: tauri::Runtime>(extension: ShellExtension<R>) -> ShellExtension<R> {
    extension
        .manage(FixtureState(42))
        .plugin(tauri_plugin_fixture::init())
}
