// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Lists of values": the items of a list are checked and sent one by one, and none is empty,
//! repeated or more than the input takes.

use serde_json::json;

use crate::built_requests::{request_of, take_only_query_inputs, wrong_value};
use crate::rendered_answers::catalog_with;

#[test]
fn list_of_values() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["shelf"] = json!({
            "is": "choice", "values": ["a", "b", "c"], "hint": { "en": "A shelf" }
        });
        take_only_query_inputs(catalog, &[("shelves", "shelf")]);
        catalog["types"][0]["inputs"][0]["max_items"] = json!(2);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [" a ,  b ", "a,a", "a,,b", "a,", "a,b,c", "", "a,\tb"]
            .map(|shelves| request_of(&catalog, &[("shelves", shelves)])),
        [
            Ok("/v1/rooms?shelves=a%2Cb".to_owned()),
            Err(wrong_value("shelves")),
            Err(wrong_value("shelves")),
            Err(wrong_value("shelves")),
            Err(wrong_value("shelves")),
            Err(wrong_value("shelves")),
            Err(wrong_value("shelves")),
        ]
    );
}

#[test]
fn items_repeat_by_the_text_that_is_sent() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["floor"] =
            json!({ "is": "integer", "min": 0, "max": 9, "hint": { "en": "A floor" } });
        catalog["kinds"]["height"] = json!({ "is": "decimal", "hint": { "en": "A height" } });
        take_only_query_inputs(catalog, &[("floors", "floor"), ("heights", "height")]);
        catalog["types"][0]["inputs"][0]["max_items"] = json!(2);
        catalog["types"][0]["inputs"][1]["max_items"] = json!(2);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [("floors", "1,01"), ("heights", "1,1.0")].map(|given| request_of(&catalog, &[given])),
        [
            Err(wrong_value("floors")),
            Ok("/v1/rooms?heights=1%2C1.0".to_owned()),
        ]
    );
}

#[test]
fn aliases_cannot_add_or_repeat_an_item() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["shelf"] = json!({
            "is": "choice", "values": ["a", "x,y"], "hint": { "en": "A shelf" },
            "aliases": { "First": "a", "Both": "x,y" }
        });
        take_only_query_inputs(catalog, &[("shelves", "shelf")]);
        catalog["types"][0]["inputs"][0]["max_items"] = json!(3);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        ["first,a", "both,a"].map(|shelves| request_of(&catalog, &[("shelves", shelves)])),
        [Err(wrong_value("shelves")), Err(wrong_value("shelves"))]
    );
}
