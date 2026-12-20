// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The runner assertion (G33) and the per-run service name.

use std::env;

/// Fails loudly, before any keychain is touched, unless the test runs on a GitHub-hosted runner.
pub fn assert_github_hosted_runner() {
    assert_eq!(
        env::var("GITHUB_ACTIONS").as_deref(),
        Ok("true"),
        "os-keychain tests run only on GitHub Actions runners, never on a local machine"
    );
    assert_eq!(
        env::var("RUNNER_ENVIRONMENT").as_deref(),
        Ok("github-hosted"),
        "os-keychain tests run only on GitHub-hosted runners, never on a self-hosted machine"
    );
}

/// A valid bundle id unique to this workflow run, attempt and test, used as the keychain service.
///
/// # Errors
///
/// [`env::VarError`] when the run id or attempt variable of GitHub Actions is not set.
pub fn per_run_bundle_id(test: &str) -> Result<String, env::VarError> {
    let run = env::var("GITHUB_RUN_ID")?;
    let attempt = env::var("GITHUB_RUN_ATTEMPT")?;
    Ok(format!(
        "com.example.os-keychain-test-{run}-{attempt}-{test}"
    ))
}
