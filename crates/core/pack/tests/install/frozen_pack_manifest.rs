// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Frozen pack manifest": the payload type, the known `format_version` and strict
//! base64 asset data, each pack signed by the sample publisher and listed in the valid chain.

use nolishido_pack::PackError;
use nolishido_trust::{MalformedReason, TrustError};
use serde_json::{Value, json};

use crate::publishers_list_payload::sample_publisher_keys;
use crate::sample_pack::{sample_manifest, signed_pack};
use crate::signed_envelope::{REGISTRY_INDEX_PAYLOAD_TYPE, signed_text_by};
use crate::valid_chain::ValidChain;

#[test]
fn unknown_format_version_is_refused() {
    let mut manifest = sample_manifest().expect("the sample manifest is a JSON object");
    manifest.insert("format_version".to_owned(), json!(2));
    let envelope = signed_pack(&Value::Object(manifest).to_string());
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        matches!(result, Err(PackError::UnknownFormatVersion)),
        "expected UnknownFormatVersion, got {result:?}"
    );
}

#[test]
fn pack_envelope_with_another_payload_type_is_refused() {
    let manifest = sample_manifest().expect("the sample manifest is a JSON object");
    let envelope = signed_text_by(
        &sample_publisher_keys(),
        REGISTRY_INDEX_PAYLOAD_TYPE,
        &Value::Object(manifest).to_string(),
    );
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        matches!(result, Err(PackError::Trust(TrustError::WrongPayloadType))),
        "expected Trust(WrongPayloadType), got {result:?}"
    );
}

#[test]
fn asset_data_that_is_not_strict_base64_is_refused() {
    let mut manifest = sample_manifest().expect("the sample manifest is a JSON object");
    // "Sample asset." in standard base64 without its "==" padding.
    manifest.insert(
        "assets".to_owned(),
        json!({ "logo": { "media_type": "text/plain", "data": "U2FtcGxlIGFzc2V0Lg" } }),
    );
    let envelope = signed_pack(&Value::Object(manifest).to_string());
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        matches!(
            result,
            Err(PackError::Malformed {
                reason: MalformedReason::Base64,
                ..
            })
        ),
        "expected Malformed(Base64), got {result:?}"
    );
}
