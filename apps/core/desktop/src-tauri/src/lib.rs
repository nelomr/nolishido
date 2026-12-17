// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Neutral desktop shell app: composition root over the shell library.

pub mod tray_icons;

/// Runs the neutral shell app with its own Tauri context.
///
/// # Errors
///
/// Returns the Tauri error when the application fails to start.
pub fn run() -> Result<(), tauri::Error> {
    nolishido_shell::run_with(tauri::generate_context!(), tray_icons::SHELL_TRAY_ICONS)
}
