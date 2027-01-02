// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// #region commands
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(
                tauri_build::AppManifest::new().commands(&["app_info", "report_ui_error"]),
            )
            .plugin(
                "words",
                tauri_build::InlinedPlugin::new().commands(&["count_words"]),
            ),
    )?;
    Ok(())
}
// #endregion commands
