// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::env;

use nolishido_updater::{ReleaseLocation, UpdaterConfig};

use super::HarnessError;
use super::accepting_prompt::AcceptingPrompt;

/// The path of the test root envelope, made by the job after the build.
const ROOT_VARIABLE: &str = "NOLISHIDO_E2E_ROOT";

/// The release location the job serves on loopback, known only once its server listens.
const RELEASE_URL_VARIABLE: &str = "NOLISHIDO_E2E_RELEASE_URL";

/// The updater configuration from the environment: the test root read from the file at
/// [`ROOT_VARIABLE`], the release location at [`RELEASE_URL_VARIABLE`] and the accepting prompt.
pub(super) fn updater_config() -> Result<UpdaterConfig, HarnessError> {
    let root_path = variable(ROOT_VARIABLE)?;
    let embedded_root = std::fs::read(root_path).map_err(|_| HarnessError::RootUnreadable)?;
    let release_location = ReleaseLocation::parse(&variable(RELEASE_URL_VARIABLE)?)
        .ok_or(HarnessError::InvalidReleaseLocation)?;
    Ok(UpdaterConfig {
        release_location,
        embedded_root,
        prompt: Some(Box::new(AcceptingPrompt)),
    })
}

/// The value of the environment variable `name`.
fn variable(name: &'static str) -> Result<String, HarnessError> {
    env::var(name).map_err(|_| HarnessError::MissingInput(name))
}
