// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The `app_info` command: identity of the running app.

use serde::Serialize;

/// Identity of the running app, as shown by the about feature.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: String,
    identifier: String,
    product_name: String,
}

impl<R: tauri::Runtime> From<tauri::AppHandle<R>> for AppInfo {
    /// Reads the identity from the app's package info and config.
    fn from(app: tauri::AppHandle<R>) -> Self {
        let package = app.package_info();
        Self {
            version: package.version.to_string(),
            identifier: app.config().identifier.clone(),
            product_name: package.name.clone(),
        }
    }
}

/// Returns the identity of the running app.
#[tauri::command]
pub fn app_info<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> AppInfo {
    AppInfo::from(app)
}
