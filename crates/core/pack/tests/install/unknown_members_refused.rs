// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Unknown members refused": members the frozen format does not define and JSON
//! values that are not objects, each pack signed by the sample publisher and listed in the valid
//! chain; and requirement "Null never stands for an absent section".

use nolishido_pack::PackError;
use nolishido_trust::MalformedReason;
use serde_json::{Value, json};

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::sample_pack::{SAMPLE_API_HOST, sample_manifest, signed_pack};
use crate::valid_chain::ValidChain;

#[test]
fn manifest_with_an_unknown_member_is_refused() {
    let mut top_level = sample_manifest().expect("the sample manifest is a JSON object");
    top_level.insert("homepage".to_owned(), json!("https://example.org"));
    let mut in_api = sample_manifest().expect("the sample manifest is a JSON object");
    in_api.insert(
        "api".to_owned(),
        json!({ "hosts": [SAMPLE_API_HOST], "base_url": "https://api.example.org" }),
    );
    let top_level_envelope = signed_pack(&Value::Object(top_level).to_string());
    let in_api_envelope = signed_pack(&Value::Object(in_api).to_string());
    let top_level_chain =
        ValidChain::listing(&top_level_envelope).expect("the valid chain lists the pack");
    let in_api_chain =
        ValidChain::listing(&in_api_envelope).expect("the valid chain lists the pack");

    let top_level_result = top_level_chain.install(&top_level_envelope);
    let in_api_result = in_api_chain.install(&in_api_envelope);

    assert!(
        matches!(
            top_level_result,
            Err(PackError::Malformed {
                reason: MalformedReason::Shape,
                ..
            })
        ),
        "expected Malformed(Shape) for a top-level member, got {top_level_result:?}"
    );
    assert!(
        matches!(
            in_api_result,
            Err(PackError::Malformed {
                reason: MalformedReason::Shape,
                ..
            })
        ),
        "expected Malformed(Shape) for a member inside api, got {in_api_result:?}"
    );
}

#[test]
fn manifest_or_section_given_as_a_non_object_json_value_is_refused() {
    let manifest = sample_manifest().expect("the sample manifest is a JSON object");
    let mut catalog_array = manifest.clone();
    catalog_array.insert("catalog".to_owned(), json!([]));
    // The whole sample manifest, wrapped in a JSON array.
    let array_envelope = signed_pack(&json!([Value::Object(manifest)]).to_string());
    let catalog_envelope = signed_pack(&Value::Object(catalog_array).to_string());
    let array_chain = ValidChain::listing(&array_envelope).expect("the valid chain lists the pack");
    let catalog_chain =
        ValidChain::listing(&catalog_envelope).expect("the valid chain lists the pack");

    let array_result = array_chain.install(&array_envelope);
    let catalog_result = catalog_chain.install(&catalog_envelope);

    assert!(
        matches!(
            array_result,
            Err(PackError::Malformed {
                reason: MalformedReason::Shape,
                ..
            })
        ),
        "expected Malformed(Shape) for a manifest array, got {array_result:?}"
    );
    assert!(
        matches!(
            catalog_result,
            Err(PackError::Malformed {
                reason: MalformedReason::Shape,
                ..
            })
        ),
        "expected Malformed(Shape) for a catalog array, got {catalog_result:?}"
    );
}

#[test]
fn manifest_with_a_null_section_is_refused() {
    let not_refused: Vec<(&str, Result<&str, PackError>)> = [
        "identity",
        "catalog",
        "api",
        "disclaimer",
        "theme",
        "companion",
        "blocks",
        "entity_kinds",
        "onboarding",
        "required_modules",
        "assets",
    ]
    .into_iter()
    .map(|member| {
        let envelope = signed_sample_pack_with(|manifest| {
            manifest.insert(member.to_owned(), Value::Null);
        })
        .expect("the sample manifest is a JSON object");
        let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");
        (member, chain.install(&envelope).map(|_| "installed"))
    })
    .filter(|(_, result)| {
        !matches!(
            result,
            Err(PackError::Malformed {
                reason: MalformedReason::Shape,
                ..
            })
        )
    })
    .collect();

    assert!(
        not_refused.is_empty(),
        "expected Malformed(Shape) for every member, got {not_refused:?}"
    );
}
