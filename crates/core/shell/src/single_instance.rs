// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Single-instance plugin: a second launch focuses the running main window.

use tauri::Runtime;
use tauri::plugin::TauriPlugin;

use crate::window_events;

/// Builds the single-instance plugin; it must be registered first on the builder.
#[must_use]
pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    tauri_plugin_single_instance::init(|app, _args, _cwd| window_events::focus_main_window(app))
}
