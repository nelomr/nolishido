// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The inputs of one update check of a release pair, owned so a scenario changes only the input it
//! names: the updater plugin's response, the version and url it offers, the timestamp bytes, the
//! running target and the running version, verified through `verify_release` against the
//! Nolishido root.

use nolishido_trust::AwsLcSha256;
use nolishido_updater::{ReleaseCheck, UpdaterError, VerifiedUpdate, verify_release};
use serde_json::{Value, json};
use url::Url;

use crate::fake_clock::FakeClock;
use crate::release_pair::{RUNNING_VERSION, ReleasePair};
use crate::release_payloads::{DARWIN_AARCH64, DARWIN_AARCH64_URL, VERSION};
use crate::signed_envelope::with_fake_algorithms;
use crate::trusted_root::NolishidoRoles;

/// The inputs of one update check.
pub struct UpdateCheck {
    pub response: Value,
    pub offered_version: String,
    pub offered_url: String,
    pub timestamp: Option<String>,
    pub running_target: String,
    pub running_version: String,
}

impl UpdateCheck {
    /// The update check `ReleasePair::verified_at` runs for `pair`: the response carries the
    /// manifest envelope as its `release_manifest` object, the plugin offers version `0.4.0` at the
    /// `darwin-aarch64` url, the timestamp envelope is found, and the app runs version `0.3.0` on
    /// `darwin-aarch64`.
    pub fn of(pair: &ReleasePair) -> Self {
        Self {
            response: json!({ "release_manifest": pair.manifest.clone() }),
            offered_version: VERSION.to_owned(),
            offered_url: DARWIN_AARCH64_URL.to_owned(),
            timestamp: Some(pair.timestamp.to_string()),
            running_target: DARWIN_AARCH64.to_owned(),
            running_version: RUNNING_VERSION.to_owned(),
        }
    }

    /// What `verify_release` answers for this check against the primary root of `roles` at `now`.
    /// A trust root the fixture fails to build surfaces as its trust refusal, and an offered url
    /// that fails to parse as `UrlMismatch`; the scenarios offer well-formed urls only.
    pub fn verified_at(
        &self,
        roles: &NolishidoRoles,
        now: u64,
    ) -> Result<VerifiedUpdate, UpdaterError> {
        let roots = roles.trust_roots()?;
        let offered_url = Url::parse(&self.offered_url).map_err(|_| UpdaterError::UrlMismatch)?;
        let check = ReleaseCheck {
            response: &self.response,
            offered_version: &self.offered_version,
            offered_url: &offered_url,
            timestamp: self.timestamp.as_deref().map(str::as_bytes),
            running_target: &self.running_target,
            running_version: &self.running_version,
        };
        with_fake_algorithms(|algorithms| {
            verify_release(
                roots.primary(),
                &check,
                algorithms,
                &AwsLcSha256,
                &FakeClock::at(now),
            )
        })
    }
}
