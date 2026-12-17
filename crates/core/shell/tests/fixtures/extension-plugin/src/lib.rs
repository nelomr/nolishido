// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Fixture plugin for the shell extension tests: one command reading a state the app manages.

/// State the fixture app manages through its shell extension.
pub struct FixtureState(pub u32);

/// Returns the value of the managed `FixtureState`.
#[tauri::command]
fn fixture_command(state: tauri::State<FixtureState>) -> u32 {
    let owned = state;
    owned.0
}

/// The fixture plugin, registered by the app through the shell extension.
#[must_use]
pub fn init<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("fixture")
        .invoke_handler(tauri::generate_handler![fixture_command])
        .build()
}
