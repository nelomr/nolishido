// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Log plugin and startup entry for the neutral shell.

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Runtime};
use tauri_plugin_log::log::{LevelFilter, info};
use tauri_plugin_log::{RotationStrategy, Target, TargetKind};

use crate::logged_crates;

const LOG_FILE_NAME: &str = "nolishido";
const MAX_FILE_SIZE_BYTES: u128 = 5 * 1024 * 1024;
const KEPT_FILES: usize = 5;

/// Builds the log plugin: the app log directory only, rotated at 5 MiB, keeping 5 files.
///
/// It takes the records of the `nolishido` crates alone: `nolishido`, and those whose name begins
/// with `nolishido_`. Those of any other crate are left out at every level, the crate of the app
/// included: for that one, use [`log_plugin_for`].
#[must_use]
pub fn log_plugin<R: Runtime>() -> TauriPlugin<R> {
    log_plugin_taking(None)
}

/// As [`log_plugin`], and it also takes the records of the crate `app_crate`, named as in its
/// `Cargo.toml`, and of the crates whose name is that one followed by `_`. So `my-app` also takes
/// those of `my_app_lib`.
#[must_use]
pub fn log_plugin_for<R: Runtime>(app_crate: &str) -> TauriPlugin<R> {
    log_plugin_taking(Some(app_crate.to_owned()))
}

/// The one log of the shell. Its filter is asked before a record is formatted, so nothing of what
/// it leaves out is ever written.
fn log_plugin_taking<R: Runtime>(app_crate: Option<String>) -> TauriPlugin<R> {
    let level = if cfg!(debug_assertions) {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };
    tauri_plugin_log::Builder::new()
        .level(level)
        .filter(move |metadata| logged_crates::is_logged(metadata.target(), app_crate.as_deref()))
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
