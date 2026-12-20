// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::env;

use super::HarnessError;

/// Refuses, before any keychain or network use, unless the process runs on a GitHub-hosted runner:
/// `GITHUB_ACTIONS` is `true` and `RUNNER_ENVIRONMENT` is `github-hosted`.
pub(super) fn require_github_hosted_runner() -> Result<(), HarnessError> {
    let on_actions = env::var("GITHUB_ACTIONS").is_ok_and(|value| value == "true");
    let hosted = env::var("RUNNER_ENVIRONMENT").is_ok_and(|value| value == "github-hosted");
    if on_actions && hosted {
        Ok(())
    } else {
        Err(HarnessError::NotGithubHostedRunner)
    }
}
