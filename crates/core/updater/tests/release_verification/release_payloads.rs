// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Release manifest and timestamp payloads as compact JSON text: a
//! well-formed manifest for version `0.4.0` with one `darwin-aarch64` target, the timestamp that
//! binds a manifest text (its SHA-256 and version) and stays fresh at the scenarios' current time,
//! and the copy of a payload with one member set.

use serde_json::{Map, Value, json};

use crate::sha256_hex::sha256_hex;

pub const VERSION: &str = "0.4.0";
pub const DARWIN_AARCH64: &str = "darwin-aarch64";
pub const DARWIN_AARCH64_URL: &str =
    "https://releases.example.test/app/0.4.0/app-universal.app.tar.gz";
/// The current time of the scenarios, after the manifest's publication.
pub const NOW: u64 = 1_767_300_000;
const DARWIN_AARCH64_SHA256_HEX: &str =
    "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
const DARWIN_AARCH64_SIZE: u64 = 1_048_576;
const MINISIGN_PUBLIC_KEY: &str = "untrusted comment: minisign public key 1F2E3D4C5B6A7980\nRWSAeZhqW0w9Ph8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
const NOTES: &str = "Fixes the tray menu on wake.";
const PUBLISHED_AT: u64 = 1_767_225_600;
/// About a year after the publication.
const MANIFEST_EXPIRES_AT: u64 = 1_798_761_600;
/// Seven days after `NOW`.
const TIMESTAMP_EXPIRES_AT: u64 = NOW + 7 * 86_400;

/// The well-formed release manifest: every required member, one `darwin-aarch64` target and notes,
/// fresh at `NOW`.
pub fn manifest() -> Map<String, Value> {
    let mut targets = Map::new();
    targets.insert(
        DARWIN_AARCH64.to_owned(),
        json!({
            "url": DARWIN_AARCH64_URL,
            "sha256": DARWIN_AARCH64_SHA256_HEX,
            "size": DARWIN_AARCH64_SIZE,
        }),
    );
    let mut manifest = Map::new();
    manifest.insert("version".to_owned(), json!(VERSION));
    manifest.insert("targets".to_owned(), Value::Object(targets));
    manifest.insert("minisign_public_key".to_owned(), json!(MINISIGN_PUBLIC_KEY));
    manifest.insert("notes".to_owned(), json!(NOTES));
    manifest.insert("published_at".to_owned(), json!(PUBLISHED_AT));
    manifest.insert("expires_at".to_owned(), json!(MANIFEST_EXPIRES_AT));
    manifest
}

/// The timestamp that binds the release manifest text `manifest`: the SHA-256 of its bytes, the
/// manifest's version `0.4.0`, fresh at `NOW`.
pub fn timestamp_binding(manifest: &str) -> Map<String, Value> {
    let mut timestamp = Map::new();
    timestamp.insert(
        "manifest_sha256".to_owned(),
        json!(sha256_hex(manifest.as_bytes())),
    );
    timestamp.insert("version".to_owned(), json!(VERSION));
    timestamp.insert("expires_at".to_owned(), json!(TIMESTAMP_EXPIRES_AT));
    timestamp
}

/// `payload` with `member` set to `value`.
pub fn with(mut payload: Map<String, Value>, member: &str, value: Value) -> Map<String, Value> {
    payload.insert(member.to_owned(), value);
    payload
}

/// `manifest` with a target `key` added at `url`, of the `darwin-aarch64` target's hash and size.
pub fn with_target(mut manifest: Map<String, Value>, key: &str, url: &str) -> Map<String, Value> {
    if let Some(Value::Object(targets)) = manifest.get_mut("targets") {
        targets.insert(
            key.to_owned(),
            json!({
                "url": url,
                "sha256": DARWIN_AARCH64_SHA256_HEX,
                "size": DARWIN_AARCH64_SIZE,
            }),
        );
    }
    manifest
}

/// `manifest` with the `darwin-aarch64` target's `sha256` and `size` set to the SHA-256 and the
/// byte length of `artifact`, so `artifact` is the target's matching download.
pub fn with_artifact(mut manifest: Map<String, Value>, artifact: &[u8]) -> Map<String, Value> {
    if let Some(Value::Object(targets)) = manifest.get_mut("targets") {
        targets.insert(
            DARWIN_AARCH64.to_owned(),
            json!({
                "url": DARWIN_AARCH64_URL,
                "sha256": sha256_hex(artifact),
                "size": artifact.len(),
            }),
        );
    }
    manifest
}

/// The compact JSON text of `payload`.
pub fn text(payload: Map<String, Value>) -> String {
    Value::Object(payload).to_string()
}
