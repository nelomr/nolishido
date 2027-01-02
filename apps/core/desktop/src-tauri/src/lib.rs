// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Neutral desktop shell app: composition root over the shell library.

// #region app
pub mod tray_icons;

// #endregion app
#[cfg(nolishido_updater_e2e)]
mod updater_e2e;

/// Runs the neutral shell app with its own Tauri context.
///
/// # Errors
///
/// Returns the Tauri error when the application fails to start.
#[cfg(not(nolishido_updater_e2e))]
// #region app
pub fn run() -> Result<(), tauri::Error> {
    nolishido_shell::run_with(tauri::generate_context!(), tray_icons::SHELL_TRAY_ICONS)
}
// #endregion app

/// Runs the neutral shell app with its own Tauri context and the end-to-end updater harness.
///
/// # Errors
///
/// Returns the Tauri error when the harness refuses to start or the application fails to start.
#[cfg(nolishido_updater_e2e)]
pub fn run() -> Result<(), tauri::Error> {
    updater_e2e::run(tauri::generate_context!(), tray_icons::SHELL_TRAY_ICONS)
}
