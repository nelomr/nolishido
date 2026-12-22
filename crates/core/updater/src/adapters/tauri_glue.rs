// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The updater glue plugin: it checks for an update at setup and then every 24 hours, logs every
//! failure, and exposes no command.

mod artifact_download;
mod glue_state;
#[cfg(test)]
mod recorded_warnings;
mod root_chain_keeping;
mod system_clock;
mod update_check;
mod update_check_error;
mod update_install_error;
mod update_installer;
mod update_offer;
mod update_response;
mod updater_config;

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Manager, Runtime, async_runtime};

use glue_state::GlueState;
use update_check::check_once;
pub use updater_config::UpdaterConfig;

/// The chain file's name in the app data directory.
const CHAIN_FILE_NAME: &str = "root-chain.json";

/// The time between two update checks.
const CHECK_PERIOD: Duration = Duration::from_hours(24);

/// Marks a build compiled with the end-to-end test cfg `nolishido_updater_e2e`; logged once at
/// setup so the binary holds it, and a release check refuses any binary that does.
#[cfg(nolishido_updater_e2e)]
const E2E_TEST_BUILD_MARKER: &str = "nolishido-updater-e2e-test-build";

/// The updater glue plugin, registered by the app with its `config` after the updater and dialog
/// plugins; it exposes no command.
#[must_use]
pub fn init<R: Runtime>(config: UpdaterConfig) -> TauriPlugin<R> {
    Builder::new("nolishido-updater")
        .setup(move |app, _api| {
            #[cfg(nolishido_updater_e2e)]
            log::warn!("{E2E_TEST_BUILD_MARKER}");
            async_runtime::spawn(run_checks(app.clone(), config));
            Ok(())
        })
        .build()
}

/// Loads the trust roots once, then checks at once and every [`CHECK_PERIOD`]. A version the user
/// declines is not offered again until the next start.
async fn run_checks<R: Runtime>(app: AppHandle<R>, config: UpdaterConfig) {
    let Some(state) = started_state(&app, config).await else {
        return;
    };
    let mut declined = BTreeSet::new();
    let mut interval = tokio::time::interval(CHECK_PERIOD);
    loop {
        interval.tick().await;
        if let Err(error) = check_once(&app, &state, &mut declined).await {
            log::warn!("update check failed: {error}");
        }
    }
}

/// The glue state built from `config`, `None` (logged) when the updater cannot start.
async fn started_state<R: Runtime>(
    app: &AppHandle<R>,
    config: UpdaterConfig,
) -> Option<Arc<GlueState>> {
    let directory = app
        .path()
        .app_data_dir()
        .inspect_err(|error| log::error!("updater not started: no app data directory: {error}"))
        .ok()?;
    let running_version = app.package_info().version.to_string();
    let prompt = GlueState::prompt_or_dialog(config.prompt, app);
    let chain_path = directory.join(CHAIN_FILE_NAME);
    let loaded = async_runtime::spawn_blocking(move || {
        GlueState::load(
            config.release_location,
            &config.embedded_root,
            chain_path,
            running_version,
            prompt,
        )
    })
    .await;
    match loaded {
        Ok(Ok(state)) => Some(Arc::new(state)),
        Ok(Err(error)) => {
            log::error!("updater not started: {error}");
            None
        }
        Err(error) => {
            log::error!("updater not started: {error}");
            None
        }
    }
}
