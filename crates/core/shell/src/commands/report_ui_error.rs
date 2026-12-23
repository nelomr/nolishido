// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The `report_ui_error` command: an unexpected error of a window, on its way to the log.

use serde::Deserialize;
use tauri_plugin_log::log::{error, warn};

use crate::ui_error_report::{ReportAllowance, ReportTurn, log_entry};

/// What the window reports of an error it did not expect. There is no field for its message.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UiErrorReport {
    name: String,
    source: String,
    at: String,
}

/// A run of the app is a process, so the count is of the process and not of an app value: two apps
/// built in one process share it, and a test that counts reports needs a process of its own, which
/// nextest gives to each one.
static ALLOWANCE: ReportAllowance = ReportAllowance::new();

/// Writes an unexpected error of the window to the log.
#[tauri::command]
pub fn report_ui_error(report: UiErrorReport) {
    let UiErrorReport { name, source, at } = report;
    let turn = ALLOWANCE.take();
    if turn != ReportTurn::Over {
        error!("{}", log_entry(&name, &source, &at));
    }
    if turn == ReportTurn::Last {
        warn!("ui error limit reached: the next ones of this run are not written");
    }
}
