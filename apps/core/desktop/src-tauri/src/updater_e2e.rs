// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! End-to-end updater harness, compiled only under `--cfg nolishido_updater_e2e`. It refuses to
//! start anywhere but on a GitHub-hosted runner, installs the aws-lc-rs TLS provider, reads the test
//! root and the release url from the environment, accepts every verified update without asking,
//! and probes one keychain item: written when absent, read when present.

mod accepting_prompt;
mod harness_error;
mod harness_inputs;
mod hosted_runner;
mod keychain_probe;

use nolishido_shell::tray_icons::TrayIcons;
use nolishido_updater::UpdaterConfig;

use harness_error::HarnessError;

/// Runs the shell with the updater, the keychain probe and the updater glue plugins, in that
/// order, so the probe is done before the first update check starts.
///
/// # Errors
///
/// [`tauri::Error::Setup`] when the harness refuses to start; otherwise the Tauri error when the
/// application fails to start.
pub(crate) fn run(context: tauri::Context, tray_icons: TrayIcons) -> Result<(), tauri::Error> {
    let config = prepared_config().map_err(setup_error)?;
    nolishido_shell::run_with_extension(context, tray_icons, |extension| {
        extension
            .plugin(tauri_plugin_updater::Builder::new().build())
            .plugin(keychain_probe::init())
            .plugin(nolishido_updater::init(config))
    })
}

/// The updater configuration, once the runner is a GitHub-hosted one and the aws-lc-rs provider is
/// the process default.
fn prepared_config() -> Result<UpdaterConfig, HarnessError> {
    hosted_runner::require_github_hosted_runner()?;
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .map_err(|_| HarnessError::CryptoProviderTaken)?;
    harness_inputs::updater_config()
}

/// The Tauri setup error carrying `error`.
fn setup_error(error: HarnessError) -> tauri::Error {
    tauri::Error::Setup(Box::<dyn std::error::Error>::from(error).into())
}
