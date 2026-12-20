// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Release manifest payloads as compact JSON bytes: a well-formed manifest
//! for version `0.4.0` with one `darwin-aarch64` target, notes and both times, and the check that a
//! list of payloads is refused as malformed.

use nolishido_updater::{ReleaseManifest, TargetKey, UpdaterError};
use serde_json::{Map, Value, json};

pub const VERSION: &str = "0.4.0";
pub const DARWIN_AARCH64: &str = "darwin-aarch64";
pub const DARWIN_AARCH64_URL: &str =
    "https://releases.example.test/app/0.4.0/app-universal.app.tar.gz";
pub const DARWIN_AARCH64_SHA256_HEX: &str =
    "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
pub const DARWIN_AARCH64_SHA256: [u8; 32] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
];
pub const DARWIN_AARCH64_SIZE: u64 = 1_048_576;
pub const MINISIGN_PUBLIC_KEY: &str = "untrusted comment: minisign public key 1F2E3D4C5B6A7980\nRWSAeZhqW0w9Ph8AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
pub const NOTES: &str = "Fixes the tray menu on wake.";
pub const PUBLISHED_AT: u64 = 1_767_225_600;
pub const EXPIRES_AT: u64 = 1_798_761_600;

/// A target object of `url`, `sha256` (as text) and `size`.
pub fn target(url: &str, sha256_hex: &str, size: u64) -> Value {
    json!({ "url": url, "sha256": sha256_hex, "size": size })
}

/// The `darwin-aarch64` target the well-formed manifest lists.
pub fn darwin_aarch64_target() -> Value {
    target(
        DARWIN_AARCH64_URL,
        DARWIN_AARCH64_SHA256_HEX,
        DARWIN_AARCH64_SIZE,
    )
}

/// The well-formed release manifest: every required member, one `darwin-aarch64` target and notes.
pub fn manifest() -> Map<String, Value> {
    let mut targets = Map::new();
    targets.insert(DARWIN_AARCH64.to_owned(), darwin_aarch64_target());
    let mut manifest = Map::new();
    manifest.insert("version".to_owned(), json!(VERSION));
    manifest.insert("targets".to_owned(), Value::Object(targets));
    manifest.insert("minisign_public_key".to_owned(), json!(MINISIGN_PUBLIC_KEY));
    manifest.insert("notes".to_owned(), json!(NOTES));
    manifest.insert("published_at".to_owned(), json!(PUBLISHED_AT));
    manifest.insert("expires_at".to_owned(), json!(EXPIRES_AT));
    manifest
}

/// The well-formed release manifest with `member` set to `value`.
pub fn manifest_with(member: &str, value: Value) -> Map<String, Value> {
    let mut manifest = manifest();
    manifest.insert(member.to_owned(), value);
    manifest
}

/// The compact JSON text of `manifest`.
pub fn text(manifest: Map<String, Value>) -> String {
    Value::Object(manifest).to_string()
}

/// The compact JSON payload bytes of `manifest`.
pub fn bytes(manifest: Map<String, Value>) -> Vec<u8> {
    text(manifest).into_bytes()
}

/// The cases whose payload `ReleaseManifest::parse` does not refuse as `ManifestMalformed`, with
/// what each parse returned.
pub fn not_refused_as_malformed(
    cases: Vec<(&'static str, Vec<u8>)>,
) -> Vec<(&'static str, Result<&'static str, UpdaterError>)> {
    cases
        .into_iter()
        .map(|(case, payload)| {
            let result = ReleaseManifest::parse(&payload).map(|_| "read");
            (case, result)
        })
        .filter(|(_, result)| !matches!(result, Err(UpdaterError::ManifestMalformed)))
        .collect()
}

/// The url, SHA-256 and size of the `darwin-aarch64` target the well-formed manifest lists.
pub fn darwin_aarch64_target_held() -> (String, [u8; 32], u64) {
    (
        DARWIN_AARCH64_URL.to_owned(),
        DARWIN_AARCH64_SHA256,
        DARWIN_AARCH64_SIZE,
    )
}

/// The url, SHA-256 and size of the `darwin-aarch64` target `read` holds, `None` when it holds no
/// such target.
pub fn darwin_aarch64_target_read(read: &ReleaseManifest) -> Option<(String, [u8; 32], u64)> {
    let key = TargetKey::parse(DARWIN_AARCH64)?;
    read.target(&key).map(|target| {
        (
            target.url().as_str().to_owned(),
            target.sha256(),
            target.size(),
        )
    })
}
