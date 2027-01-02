// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Fixture app for the shell extension tests: two plugins, one managed state, one tray icon set.

use nolishido_shell::ShellExtension;
use tauri_plugin_fixture::FixtureState;

// #region app
pub mod tray_icons;
mod words;

// #endregion app
/// Registers the plugins and the managed state of the fixture on the shell extension.
#[must_use]
pub fn extend<R: tauri::Runtime>(extension: ShellExtension<R>) -> ShellExtension<R> {
    extension
        .manage(FixtureState(42))
        .plugin(tauri_plugin_fixture::init())
        .plugin(words::init())
}

/// Runs the fixture app with the plugin of its own command.
///
/// # Errors
///
/// Returns the Tauri error when the application fails to start.
// #region app
pub fn run() -> Result<(), tauri::Error> {
    nolishido_shell::run_with_extension(
        tauri::generate_context!(),
        tray_icons::SHELL_TRAY_ICONS,
        |extension| extension.plugin(words::init()),
    )
}
// #endregion app
