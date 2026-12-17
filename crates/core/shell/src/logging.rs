// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Log plugin and startup entry for the neutral shell.

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Runtime};
use tauri_plugin_log::log::{LevelFilter, info};
use tauri_plugin_log::{RotationStrategy, Target, TargetKind};

const LOG_FILE_NAME: &str = "nolishido";
const MAX_FILE_SIZE_BYTES: u128 = 5 * 1024 * 1024;
const KEPT_FILES: usize = 5;

/// Builds the log plugin: the app log directory only, rotated at 5 MiB, keeping 5 files.
#[must_use]
pub fn log_plugin<R: Runtime>() -> TauriPlugin<R> {
    let level = if cfg!(debug_assertions) {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };
    tauri_plugin_log::Builder::new()
        .level(level)
        .clear_targets()
        .target(Target::new(TargetKind::LogDir {
            file_name: Some(LOG_FILE_NAME.into()),
        }))
        .max_file_size(MAX_FILE_SIZE_BYTES)
        .rotation_strategy(RotationStrategy::KeepSome(KEPT_FILES))
        .build()
}

/// Writes the startup entry with the app version and identifier.
pub fn log_startup<R: Runtime>(app: &AppHandle<R>) {
    info!(
        "startup version={} identifier={}",
        app.package_info().version,
        app.config().identifier
    );
}
