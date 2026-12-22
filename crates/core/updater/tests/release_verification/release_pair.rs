// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A release manifest envelope and a timestamp envelope, verified through `verify_release` against
//! the Nolishido root as an update check of version `0.4.0` on `darwin-aarch64`: the update response
//! carries the manifest envelope as its `release_manifest` object, no release manifest is kept, the
//! app runs version `0.3.0` on `darwin-aarch64`, and the fake clock reads the given time.

use nolishido_updater::{UpdaterError, VerifiedUpdate};
use serde_json::{Map, Value, json};

use crate::release_payloads::{manifest, text, timestamp_binding, with};
use crate::signed_envelope::{RELEASE_MANIFEST_PAYLOAD_TYPE, TIMESTAMP_PAYLOAD_TYPE, signed_by};
use crate::trusted_root::NolishidoRoles;
use crate::update_check::UpdateCheck;

/// The running app version of the scenarios, older than the manifest's.
pub const RUNNING_VERSION: &str = "0.3.0";

/// The release manifest envelope and the timestamp envelope of one update check.
pub struct ReleasePair {
    pub manifest: Value,
    pub timestamp: Value,
}

impl ReleasePair {
    /// The well-formed manifest signed by the `release` keys and the timestamp that binds it
    /// signed by the `timestamp` keys, both fresh at `NOW`.
    pub fn valid(roles: &NolishidoRoles) -> Self {
        Self::bound(roles, manifest())
    }

    /// The manifest `manifest` signed by the `release` keys and the timestamp that binds it signed
    /// by the `timestamp` keys.
    pub fn bound(roles: &NolishidoRoles, manifest: Map<String, Value>) -> Self {
        let manifest = text(manifest);
        let timestamp = text(timestamp_binding(&manifest));
        Self::signed(roles, &manifest, &timestamp)
    }

    /// The well-formed manifest set to `version` signed by the `release` keys and the timestamp
    /// that binds it, naming `version`, signed by the `timestamp` keys.
    pub fn of_version(roles: &NolishidoRoles, version: &str) -> Self {
        let manifest = text(with(manifest(), "version", json!(version)));
        let timestamp = with(timestamp_binding(&manifest), "version", json!(version));
        Self::signed(roles, &manifest, &text(timestamp))
    }

    /// The manifest text `manifest` signed by the `release` keys and the timestamp text
    /// `timestamp` signed by the `timestamp` keys.
    pub fn signed(roles: &NolishidoRoles, manifest: &str, timestamp: &str) -> Self {
        Self {
            manifest: signed_by(&roles.release, RELEASE_MANIFEST_PAYLOAD_TYPE, manifest),
            timestamp: signed_by(&roles.timestamp, TIMESTAMP_PAYLOAD_TYPE, timestamp),
        }
    }

    /// The update that the check of this pair offers against the primary root of `roles` at `now`.
    /// A trust root the fixture fails to build surfaces as its trust refusal, not a refusal the
    /// scenarios of signing, binding and expiry expect.
    pub fn verified_at(
        &self,
        roles: &NolishidoRoles,
        now: u64,
    ) -> Result<VerifiedUpdate, UpdaterError> {
        UpdateCheck::of(self).verified_at(roles, now)
    }
}
