// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The inputs of one update check of a release pair, owned so a scenario changes only the input it
//! names: the update response, the timestamp bytes, the kept release manifest, the running target and
//! the running version, verified through `verify_release` against the Nolishido root or a trusted
//! root the scenario gives.

use nolishido_trust::{AwsLcSha256, TrustRoot};
use nolishido_updater::{
    ReleaseCheck, UpdaterError, VerifiedRelease, VerifiedUpdate, verify_release,
};
use serde_json::{Value, json};

use crate::fake_clock::FakeClock;
use crate::release_pair::{RUNNING_VERSION, ReleasePair};
use crate::release_payloads::DARWIN_AARCH64;
use crate::signed_envelope::with_fake_algorithms;
use crate::trusted_root::NolishidoRoles;

/// The inputs of one update check.
pub struct UpdateCheck {
    pub response: Value,
    pub timestamp: Option<String>,
    pub kept_manifest: Option<String>,
    pub running_target: String,
    pub running_version: String,
}

impl UpdateCheck {
    /// The update check `ReleasePair::verified_at` runs for `pair`: the response carries the
    /// manifest envelope as its `release_manifest` object, the timestamp envelope is found, no
    /// release manifest is kept, and the app runs version `0.3.0` on `darwin-aarch64`.
    pub fn of(pair: &ReleasePair) -> Self {
        Self {
            response: json!({ "release_manifest": pair.manifest.clone() }),
            timestamp: Some(pair.timestamp.to_string()),
            kept_manifest: None,
            running_target: DARWIN_AARCH64.to_owned(),
            running_version: RUNNING_VERSION.to_owned(),
        }
    }

    /// The update this check offers against the primary root of `roles` at `now`: the release
    /// verified, then the update it is for the running app.
    pub fn verified_at(
        &self,
        roles: &NolishidoRoles,
        now: u64,
    ) -> Result<VerifiedUpdate, UpdaterError> {
        self.release_verified_at(roles, now)
            .and_then(VerifiedRelease::into_update)
    }

    /// What `verify_release` answers for this check against the primary root of `roles` at `now`: a
    /// verified release is a confirmed check, a refusal a failed one. A trust root the fixture fails
    /// to build surfaces as its trust refusal.
    pub fn release_verified_at(
        &self,
        roles: &NolishidoRoles,
        now: u64,
    ) -> Result<VerifiedRelease, UpdaterError> {
        let roots = roles.trust_roots()?;
        self.release_verified_against(roots.primary(), now)
    }

    /// What `verify_release` answers for this check against the trusted `primary` root at `now`.
    pub fn release_verified_against(
        &self,
        primary: &TrustRoot,
        now: u64,
    ) -> Result<VerifiedRelease, UpdaterError> {
        let check = ReleaseCheck {
            response: &self.response,
            timestamp: self.timestamp.as_deref().map(str::as_bytes),
            kept_manifest: self.kept_manifest.as_deref().map(str::as_bytes),
            running_target: &self.running_target,
            running_version: &self.running_version,
        };
        with_fake_algorithms(|algorithms| {
            verify_release(
                primary,
                &check,
                algorithms,
                &AwsLcSha256,
                &FakeClock::at(now),
            )
        })
    }
}
