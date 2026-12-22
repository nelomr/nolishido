// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The release documents of a version as the release location serves them: an update response that
//! carries the manifest, with one `darwin-aarch64` target, and the timestamp that binds it, each
//! signed by the key of its role and fresh at [`NOW`].

use serde_json::{Value, json};

use super::fake_signing::{sha256_hex, signed_envelope};
use super::signed_root::{RELEASE_SEED, TIMESTAMP_SEED};

/// The current time of the tests that check a release.
pub(super) const NOW: u64 = 1_800_000_000;
/// The only target of the release.
pub(super) const TARGET: &str = "darwin-aarch64";
/// The url of that target.
pub(super) const TARGET_URL: &str = "https://releases.example.test/app/update.app.tar.gz";

const MANIFEST_PAYLOAD_TYPE: &str = "application/vnd.nolishido.release-manifest+json";
const TIMESTAMP_PAYLOAD_TYPE: &str = "application/vnd.nolishido.timestamp+json";
const MINISIGN_PUBLIC_KEY: &str = "untrusted comment: minisign public key 1F2E3D4C5B6A7980\nRWSAeZhqW0w9Ph8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

/// The documents of one release.
pub(super) struct SignedRelease {
    /// The update response, which also has a member that only the plugin reads.
    pub(super) response: Value,
    /// The bytes of the timestamp.
    pub(super) timestamp: Vec<u8>,
}

impl SignedRelease {
    /// The release of `version`.
    pub(super) fn of(version: &str) -> Self {
        let target = json!({ "url": TARGET_URL, "sha256": "00".repeat(32), "size": 1 });
        let manifest = json!({
            "version": version,
            "targets": { TARGET: target },
            "minisign_public_key": MINISIGN_PUBLIC_KEY,
            "published_at": NOW - 1,
            "expires_at": NOW + 1,
        });
        let timestamp = json!({
            "manifest_sha256": sha256_hex(manifest.to_string().as_bytes()),
            "version": version,
            "expires_at": NOW + 1,
        });
        Self {
            response: json!({
                "pub_date": "2027-01-15T08:00:00Z",
                "release_manifest":
                    signed_envelope(RELEASE_SEED, MANIFEST_PAYLOAD_TYPE, &manifest),
            }),
            timestamp: signed_envelope(TIMESTAMP_SEED, TIMESTAMP_PAYLOAD_TYPE, &timestamp)
                .to_string()
                .into_bytes(),
        }
    }
}
