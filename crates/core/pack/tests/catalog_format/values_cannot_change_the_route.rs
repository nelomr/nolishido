// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Values cannot change the route": every byte of a value that means something in a URL is
//! encoded, and no value is a dot segment of the path.

use serde_json::json;

use crate::built_requests::{request_of, take_only_query_inputs, wrong_value};
use crate::minimal_catalog::append_query_input;
use crate::rendered_answers::catalog_with;

#[test]
fn reserved_characters_are_encoded() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["printable"] = json!({
            "is": "pattern", "pattern": "[ -~]+", "hint": { "en": "Any printable text" }
        });
        catalog["types"][0]["inputs"][0]["kind"] = json!("printable");
        append_query_input(catalog, "note", "printable");
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [("a/../b?c", "x&y=1 #"), ("AZaz09-._~", "AZaz09-._~")]
            .map(|(branch, note)| request_of(&catalog, &[("branch", branch), ("note", note)])),
        [
            Ok("/v1/branches/a%2F..%2Fb%3Fc?note=x%26y%3D1%20%23".to_owned()),
            Ok("/v1/branches/AZaz09-._~?note=AZaz09-._~".to_owned()),
        ]
    );
}

#[test]
fn characters_outside_ascii_are_encoded() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["words"] =
            json!({ "is": "pattern", "pattern": "[^/]+", "hint": { "en": "Any words" } });
        take_only_query_inputs(catalog, &[("note", "words")]);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        request_of(&catalog, &[("note", "á\n")]),
        Ok("/v1/rooms?note=%C3%A1%0A".to_owned())
    );
}

#[test]
fn dot_segment_is_refused() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["dotted"] = json!({
            "is": "pattern", "pattern": "[a-z.]+", "hint": { "en": "A name with dots" },
            "aliases": { "Upper Floor": ".." }
        });
        catalog["types"][0]["inputs"][0]["kind"] = json!("dotted");
        append_query_input(catalog, "note", "dotted");
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [
            request_of(&catalog, &[("branch", ".")]),
            request_of(&catalog, &[("branch", "..")]),
            request_of(&catalog, &[("branch", "upper floor")]),
            request_of(&catalog, &[("branch", "central"), ("note", "..")]),
        ],
        [
            Err(wrong_value("branch")),
            Err(wrong_value("branch")),
            Err(wrong_value("branch")),
            Ok("/v1/branches/central?note=..".to_owned()),
        ]
    );
}
