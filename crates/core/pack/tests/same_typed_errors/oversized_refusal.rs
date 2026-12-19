// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Oversized refusal reproduces on the native verifier": two packs correctly signed at
//! test time from the golden sample manifest, one whose envelope is over 25 MiB and one holding an
//! asset over 5 MiB within a total under 25 MiB, are refused by `validate_pack` with the codes
//! `@nolishido/pack-sdk` gives (`Oversized.Pack`, `Oversized.Asset`; its half is
//! `pack_sdk_validates_packs.test.ts`).

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Map, Value, json};

use crate::generated_publisher::GeneratedPublisher;

const SAMPLE_PACK: &str = include_str!("../golden/sample_pack.json");

/// 25 MiB: the pack total limit, on the envelope bytes.
const PACK_LIMIT: usize = 26_214_400;

/// 5 MiB: the per-asset limit, on the decoded bytes.
const ASSET_LIMIT: usize = 5_242_880;

/// 4 MiB: the decoded size of each filler asset of the oversized pack, under the asset limit.
const WITHIN_LIMIT_ASSET_LEN: usize = 4_194_304;

/// An asset entry whose `data` is `decoded_len` bytes in standard base64.
fn asset_of(decoded_len: usize) -> Value {
    json!({
        "media_type": "application/octet-stream",
        "data": STANDARD.encode(vec![0x5a_u8; decoded_len]),
    })
}

/// The text of the golden sample manifest with its `assets` replaced by `assets`.
fn sample_manifest_with_assets(assets: Value) -> Result<String, serde_json::Error> {
    let mut manifest: Map<String, Value> = serde_json::from_str(SAMPLE_PACK)?;
    manifest.insert("assets".to_owned(), assets);
    Ok(Value::Object(manifest).to_string())
}

#[test]
fn oversized_refusal_reproduces_on_the_native_verifier() {
    let publisher = GeneratedPublisher::generate().expect("aws-lc-rs generates the key pairs");
    let fillers = json!({
        "filler-1": asset_of(WITHIN_LIMIT_ASSET_LEN),
        "filler-2": asset_of(WITHIN_LIMIT_ASSET_LEN),
        "filler-3": asset_of(WITHIN_LIMIT_ASSET_LEN),
        "filler-4": asset_of(WITHIN_LIMIT_ASSET_LEN),
    });
    let oversized_pack_manifest =
        sample_manifest_with_assets(fillers).expect("sample_pack.json is a JSON object");
    let oversized_asset_manifest =
        sample_manifest_with_assets(json!({ "logo": asset_of(ASSET_LIMIT + 1) }))
            .expect("sample_pack.json is a JSON object");
    let oversized_pack = publisher
        .signed_pack(&oversized_pack_manifest)
        .expect("aws-lc-rs signs the oversized pack");
    let oversized_asset = publisher
        .signed_pack(&oversized_asset_manifest)
        .expect("aws-lc-rs signs the pack with an oversized asset");
    assert!(
        oversized_pack.len() > PACK_LIMIT,
        "the first envelope is over 25 MiB"
    );
    assert!(
        oversized_asset.len() <= PACK_LIMIT,
        "the second envelope is within 25 MiB"
    );

    let codes = [&oversized_pack, &oversized_asset].map(|envelope| {
        publisher
            .validate(envelope)
            .map_or_else(|error| error.code(), |()| "accepted".to_owned())
    });

    assert_eq!(codes, ["Oversized.Pack", "Oversized.Asset"]);
}
