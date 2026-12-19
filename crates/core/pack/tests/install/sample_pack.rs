// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The sample pack (G52): the manifest payload of `tests/golden/sample_pack.json`, with every
//! section, one API host, one required module and one asset, signed at test time by the sample
//! publisher; manifest texts derived from it; and the ids and names it uses.

use serde_json::{Map, Value};

use crate::publishers_list_payload::sample_publisher_keys;
use crate::signed_envelope::{PACK_PAYLOAD_TYPE, signed_text_by};

const SAMPLE_PACK: &str = include_str!("../golden/sample_pack.json");

/// The `id` of the sample manifest: the pack id the install requests.
pub const SAMPLE_PACK_ID: &str = "sample-pack";
/// The `version` of the sample manifest.
pub const SAMPLE_PACK_VERSION: u64 = 1;
/// The `publisher` of the sample manifest.
pub const SAMPLE_PUBLISHER_ID: &str = "sample-publisher";
/// The only host of the sample manifest's `api` section.
pub const SAMPLE_API_HOST: &str = "api.example.org";
/// The only module of the sample manifest's `required_modules`.
pub const SAMPLE_MODULE: &str = "sample-module";

/// The members of the sample manifest.
pub fn sample_manifest() -> Result<Map<String, Value>, serde_json::Error> {
    serde_json::from_str(SAMPLE_PACK)
}

/// The text of the manifest `members` followed by `raw_member`, written as is, so it can repeat a
/// name that a JSON map holds only once.
pub fn manifest_text_with_raw_member(members: Map<String, Value>, raw_member: &str) -> String {
    let text = Value::Object(members).to_string();
    let open = text.strip_suffix('}').unwrap_or(&text);
    format!("{open},{raw_member}}}")
}

/// An envelope of the pack payload type carrying `manifest_text`, signed by the sample publisher.
pub fn signed_pack(manifest_text: &str) -> String {
    signed_text_by(&sample_publisher_keys(), PACK_PAYLOAD_TYPE, manifest_text)
}
