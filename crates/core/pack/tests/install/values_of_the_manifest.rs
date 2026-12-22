// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Values of the manifest are limited": the JSON values outside the catalog are counted
//! right after the format version is known; each pack has the sample catalog, is signed by the sample
//! publisher and is listed in the valid chain.

use serde_json::{Map, Value, json};

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::valid_chain::installed;

/// The zeros in the theme of the sample manifest that bring it to 200,000 values outside its catalog: the
/// sample holds 25 of them, and the list of the zeros is one more.
const ZEROS_AT_THE_LIMIT: usize = 199_974;

/// Gives the theme of `manifest` a list of `zeros` zeros.
fn fill_theme(manifest: &mut Map<String, Value>, zeros: usize) {
    // Only the outermost `catalog` is left out: a member of that name deeper inside is counted.
    manifest.insert("theme".to_owned(), json!({ "catalog": vec![0; zeros] }));
}

#[test]
fn values_of_a_manifest_add_up_to_the_limit() {
    let cases = [
        (200_000, ZEROS_AT_THE_LIMIT, Ok(())),
        (
            200_001,
            ZEROS_AT_THE_LIMIT + 1,
            Err("Oversized.Values".to_owned()),
        ),
    ];

    let results = cases.each_ref().map(|(values, zeros, _)| {
        let envelope = signed_sample_pack_with(|manifest| fill_theme(manifest, *zeros))
            .expect("the sample manifest is a JSON object");
        let install = installed(&envelope).expect("the valid chain lists the pack");
        (*values, install)
    });

    assert_eq!(
        results,
        cases.map(|(values, _, expected)| (values, expected))
    );
}

#[test]
fn limit_of_values_wins_over_a_later_fault() {
    // Each manifest holds 200,001 values: the unknown member is one of them.
    let unknown_member = signed_sample_pack_with(|manifest| {
        fill_theme(manifest, ZEROS_AT_THE_LIMIT);
        manifest.insert("colour".to_owned(), json!("green"));
    })
    .expect("the sample manifest is a JSON object");
    let unknown_format = signed_sample_pack_with(|manifest| {
        fill_theme(manifest, ZEROS_AT_THE_LIMIT + 1);
        manifest.insert("format_version".to_owned(), json!(2));
    })
    .expect("the sample manifest is a JSON object");

    let member_install = installed(&unknown_member).expect("the valid chain lists the pack");
    let format_install = installed(&unknown_format).expect("the valid chain lists the pack");

    assert_eq!(
        [
            ("an unknown member", member_install),
            ("an unknown format version", format_install),
        ],
        [
            ("an unknown member", Err("Oversized.Values".to_owned())),
            (
                "an unknown format version",
                Err("UnknownFormatVersion".to_owned())
            ),
        ]
    );
}
