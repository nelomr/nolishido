// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Split values": one value is sent as two parameters, cut at the first of a character.

use serde_json::json;

use crate::built_requests::{request_of, take_only_query_inputs, wrong_value};
use crate::rendered_answers::catalog_with;

#[test]
fn one_value_sent_as_two_parameters() {
    let at_a_dot = catalog_with(|catalog| {
        catalog["kinds"]["copy"] = json!({
            "is": "pattern", "pattern": "[A-Za-z0-9.]+", "hint": { "en": "A copy and its shelf" },
            "aliases": { "Front Desk": "B1.north" }
        });
        catalog["kinds"]["floor"] =
            json!({ "is": "integer", "min": 1, "max": 9, "hint": { "en": "A floor" } });
        take_only_query_inputs(catalog, &[("copy", "copy"), ("floor", "floor")]);
        catalog["types"][0]["inputs"][0]["send"]["split"] = json!({ "at": ".", "rest": "shelf" });
    })
    .expect("the catalog is accepted");
    let at_a_colon = catalog_with(|catalog| {
        catalog["kinds"]["copy"] = json!({
            "is": "pattern", "pattern": "[ -~]+", "hint": { "en": "A copy and its shelf" }
        });
        take_only_query_inputs(catalog, &[("copy", "copy")]);
        catalog["types"][0]["inputs"][0]["send"]["split"] = json!({ "at": ":", "rest": "shelf" });
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [
            request_of(&at_a_dot, &[("copy", "B1.north.4"), ("floor", "2")]),
            request_of(&at_a_dot, &[("copy", "B1")]),
            request_of(&at_a_dot, &[("copy", "front desk")]),
            request_of(&at_a_dot, &[("copy", "B1.")]),
            request_of(&at_a_dot, &[("copy", ".x")]),
            request_of(&at_a_colon, &[("copy", "B1:north wing")]),
        ],
        [
            Ok("/v1/rooms?copy=B1&shelf=north.4&floor=2".to_owned()),
            Ok("/v1/rooms?copy=B1".to_owned()),
            Ok("/v1/rooms?copy=B1&shelf=north".to_owned()),
            Err(wrong_value("copy")),
            Err(wrong_value("copy")),
            Ok("/v1/rooms?copy=B1&shelf=north%20wing".to_owned()),
        ]
    );
}
