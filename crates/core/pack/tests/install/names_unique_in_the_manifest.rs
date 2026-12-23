// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Names unique in the manifest": a name repeated inside a map the parser reads,
//! written into the manifest text as is (a JSON map holds a name once), each pack signed by the
//! sample publisher and listed in the valid chain.

use nolishido_pack::PackError;
use nolishido_trust::MalformedReason;

use crate::sample_pack::{manifest_text_with_raw_member, sample_manifest, signed_pack};
use crate::valid_chain::ValidChain;

#[test]
fn manifest_with_a_repeated_name_inside_a_map_is_refused() {
    let mut without_assets = sample_manifest().expect("the sample manifest is a JSON object");
    without_assets.remove("assets");
    let mut without_identity = sample_manifest().expect("the sample manifest is a JSON object");
    without_identity.remove("identity");
    let logo = r#"{"media_type":"text/plain","data":"U2FtcGxlIGFzc2V0Lg=="}"#;
    let repeated_asset = manifest_text_with_raw_member(
        without_assets,
        &format!(r#""assets":{{"logo":{logo},"logo":{logo}}}"#),
    );
    let repeated_language = manifest_text_with_raw_member(
        without_identity,
        r#""identity":{"name":{"en":"Sample pack","en":"Other pack"}}"#,
    );
    let asset_envelope = signed_pack(&repeated_asset);
    let language_envelope = signed_pack(&repeated_language);
    let asset_chain = ValidChain::listing(&asset_envelope).expect("the valid chain lists the pack");
    let language_chain =
        ValidChain::listing(&language_envelope).expect("the valid chain lists the pack");

    let asset_result = asset_chain.install(&asset_envelope);
    let language_result = language_chain.install(&language_envelope);

    assert!(
        matches!(
            asset_result,
            Err(PackError::Malformed {
                reason: MalformedReason::Shape,
                ..
            })
        ),
        "expected Malformed(Shape) for a repeated asset name, got {asset_result:?}"
    );
    assert!(
        matches!(
            language_result,
            Err(PackError::Malformed {
                reason: MalformedReason::Shape,
                ..
            })
        ),
        "expected Malformed(Shape) for a repeated language key, got {language_result:?}"
    );
}
