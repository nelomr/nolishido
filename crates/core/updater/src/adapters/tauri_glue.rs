// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The updater glue plugin: it checks for an update at setup and then again while the app runs,
//! sooner after a failed check, logs every failure, tells the user when no check is confirmed for
//! long, and exposes no command. Its setup also loads the trust roots and manages [`RootChain`], so
//! the plugins that need it are registered after this one. [`RootChain::newest`] blocks, and who
//! takes metadata with the roots judges their expiry.

mod artifact_download;
#[cfg(test)]
mod fake_signing;
mod glue_state;
mod published_roots;
#[cfg(test)]
mod really_signed_root;
#[cfg(test)]
mod recorded_warnings;
mod release_confirmation;
mod root_chain;
mod root_chain_keeping;
#[cfg(test)]
mod root_versions;
#[cfg(test)]
mod signed_release;
#[cfg(test)]
mod signed_root;
#[cfg(test)]
mod started_trust;
mod system_clock;
mod update_check;
mod update_check_error;
mod update_install_error;
mod update_installer;
mod update_offer;
mod update_response;
mod updater_config;
mod user_notice;

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::hash::{BuildHasher as _, Hasher as _, RandomState};
use std::sync::Arc;

use nolishido_trust::Clock as _;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Manager, Runtime, async_runtime};

use glue_state::GlueState;
pub use root_chain::RootChain;
use system_clock::SystemClock;
use update_check::check_once;
use update_check_error::UpdateCheckError;
pub use updater_config::UpdaterConfig;
use user_notice::tell;

use crate::domain::{CheckRun, NextCheck, ReleaseVersion};

/// Marks a build compiled with the end-to-end test cfg `nolishido_updater_e2e`; logged once at
/// setup so the binary holds it, and a release check refuses any binary that does.
#[cfg(nolishido_updater_e2e)]
const E2E_TEST_BUILD_MARKER: &str = "nolishido-updater-e2e-test-build";

/// The updater glue plugin, registered by the app with its `config` after the updater and dialog
/// plugins; it exposes no command.
///
/// Its setup manages [`RootChain`], which gives the trust roots of the app to its other plugins:
/// register those that need it after this one. When the embedded root does not verify or the app
/// has no data directory, nothing is managed, the reason is logged and the app starts.
///
/// [`RootChain::newest`] blocks: call it from a blocking task. The roots given may have expired: who
/// takes metadata with them judges it.
#[must_use]
pub fn init<R: Runtime>(config: UpdaterConfig) -> TauriPlugin<R> {
    Builder::new("nolishido-updater")
        .setup(move |app, _api| {
            #[cfg(nolishido_updater_e2e)]
            log::warn!("{E2E_TEST_BUILD_MARKER}");
            if let Some(state) = started_state(app, config) {
                app.manage(RootChain::new(Arc::clone(&state)));
                async_runtime::spawn(run_checks(app.clone(), state));
            }
            Ok(())
        })
        .build()
}

/// Checks at once and again after each wait that the run of checks gives, and tells the user what it
/// says. A version the user declines is not offered again until the next start.
async fn run_checks<R: Runtime>(app: AppHandle<R>, state: Arc<GlueState>) {
    let mut declined = BTreeSet::new();
    let mut run = CheckRun::default();
    loop {
        let checked = check_once(&app, &state, &mut declined).await;
        let next = next_check(&mut run, &state, checked);
        if let Some(days) = next.notice {
            tell(&state.prompt, move |prompt| prompt.warn_unconfirmed(days));
        }
        tokio::time::sleep(next.sleep(random_number())).await;
    }
}

/// What `run` gives after the check that ended as `checked`; a failed one is logged, and the clock
/// is read again for it.
fn next_check(
    run: &mut CheckRun,
    state: &GlueState,
    checked: Result<(), UpdateCheckError>,
) -> NextCheck {
    let Err(error) = checked else {
        return run.after_confirmed();
    };
    log::warn!("update check failed: {error}");
    let now = SystemClock::read().map(|clock| clock.now());
    run.after_failed(now, state.confirmed_at())
}

/// A number that is another one at each call. It protects nothing secret.
fn random_number() -> u64 {
    RandomState::new().build_hasher().finish()
}

/// The glue state built from `config`, `None` (logged) when the updater cannot start.
fn started_state<R: Runtime>(app: &AppHandle<R>, config: UpdaterConfig) -> Option<Arc<GlueState>> {
    let directory = app
        .path()
        .app_data_dir()
        .inspect_err(|error| log::error!("updater not started: no app data directory: {error}"))
        .ok()?;
    let running_version = app.package_info().version.to_string();
    if ReleaseVersion::parse(&running_version).is_none() {
        log::warn!("the running version is not MAJOR.MINOR.PATCH, so no update will be offered");
    }
    GlueState::load(
        config.release_location,
        &config.embedded_root,
        &directory,
        running_version,
        GlueState::prompt_or_dialog(config.prompt, app),
    )
    .inspect_err(|error| log::error!("updater not started: {error}"))
    .ok()
    .map(Arc::new)
}
