// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Sample packs built to an exact size (requirement "Size limits", G37): one asset of a given
//! decoded length, or an envelope filled by assets of at most 5 MiB and padded to a given byte
//! length with JSON whitespace; and the decoded length of an asset read back from an envelope.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use crate::sample_pack::{sample_manifest, signed_pack};

/// The byte every test asset repeats (any value would do).
const ASSET_BYTE: u8 = 0x5a;

/// 5 MiB: the decoded length of the two full filler assets.
const FULL_FILLER_ASSET_LEN: usize = 5_242_880;

/// The decoded length of the third filler asset: with the two full ones it brings the sample
/// pack's envelope about a hundred bytes under 25 MiB.
const LAST_FILLER_ASSET_LEN: usize = 4_259_000;

/// The sample pack whose only asset, `logo`, decodes to `decoded_len` bytes, signed by the sample
/// publisher.
pub fn signed_pack_with_asset(decoded_len: usize) -> Result<String, serde_json::Error> {
    let mut manifest = sample_manifest()?;
    manifest.insert(
        "assets".to_owned(),
        json!({ "logo": asset_of(decoded_len) }),
    );
    Ok(signed_pack(&Value::Object(manifest).to_string()))
}

/// The sample pack whose assets are three fillers of at most 5 MiB, signed by the sample
/// publisher, its envelope padded to `envelope_len` bytes with JSON whitespace after the opening
/// brace (left as is when already longer).
pub fn signed_pack_of_length(envelope_len: usize) -> Result<String, serde_json::Error> {
    let mut manifest = sample_manifest()?;
    manifest.insert(
        "assets".to_owned(),
        json!({
            "filler-1": asset_of(FULL_FILLER_ASSET_LEN),
            "filler-2": asset_of(FULL_FILLER_ASSET_LEN),
            "filler-3": asset_of(LAST_FILLER_ASSET_LEN),
        }),
    );
    let envelope = signed_pack(&Value::Object(manifest).to_string());
    Ok(padded(&envelope, envelope_len))
}

/// The decoded length of the asset `name` of the pack manifest that `envelope` carries; `None`
/// when the envelope, its payload or the asset cannot be read.
pub fn decoded_asset_len(envelope: &str, name: &str) -> Option<usize> {
    let envelope: Value = serde_json::from_str(envelope).ok()?;
    let payload = STANDARD.decode(envelope["payload"].as_str()?).ok()?;
    let manifest: Value = serde_json::from_slice(&payload).ok()?;
    let data = STANDARD
        .decode(manifest["assets"][name]["data"].as_str()?)
        .ok()?;
    Some(data.len())
}

/// An asset entry whose `data` is `decoded_len` bytes in standard base64.
fn asset_of(decoded_len: usize) -> Value {
    json!({
        "media_type": "application/octet-stream",
        "data": STANDARD.encode(vec![ASSET_BYTE; decoded_len]),
    })
}

/// `envelope` with spaces after its opening brace up to `len` bytes; whitespace between JSON tokens
/// changes neither the payload nor its signatures.
fn padded(envelope: &str, len: usize) -> String {
    let members = envelope.strip_prefix('{').unwrap_or(envelope);
    let spaces = " ".repeat(len.saturating_sub(envelope.len()));
    format!("{{{spaces}{members}")
}
