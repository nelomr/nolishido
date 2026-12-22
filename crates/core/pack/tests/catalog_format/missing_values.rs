// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Missing values": a value that is absent, `null` or of a type its format does not read
//! prints a word, and `null` can have its own.

use serde_json::json;

use crate::rendered_answers::{catalog_with, lines_of, text_lines};

#[test]
fn absent_and_wrong_values_are_not_available() {
    let catalog = catalog_with(|catalog| {
        catalog["words"]["minutes"] = json!({ "en": " minutes" });
        catalog["tables"] = json!({ "desks": { "B1": { "en": "Main desk" } } });
        catalog["types"][0]["answer"] = json!([{
            "text": { "en": "{walk} / {open} / {state} / {desk} / {days}" },
            "values": {
                "walk": { "path": "walk", "as": "text", "unit": "minutes" },
                "open": { "path": "open", "as": "flag" },
                "state": { "path": "state", "as": "words" },
                "desk": { "path": "desk", "as": "name", "table": "desks" },
                "days": { "path": "days", "as": "list" }
            }
        }]);
    })
    .expect("the catalog is accepted");
    let responses = [
        "{}",
        r#"{ "walk": null, "open": null, "state": null, "desk": null, "days": null }"#,
        r#"{ "walk": true, "open": 1, "state": 1, "desk": 1, "days": "a" }"#,
        r#"{ "walk": {}, "open": {}, "state": {}, "desk": {}, "days": {} }"#,
        "5",
    ];

    assert_eq!(
        responses.map(|response| lines_of(&catalog, response)),
        [
            "not available / not available / not available / not available / not available",
            "not available / not available / not available / not available / not available",
            "not available / not available / not available / not available / not available",
            "not available / not available / not available / not available / not available",
            "not available / not available / not available / not available / not available",
        ]
        .map(|line| Ok(text_lines(&[line])))
    );
}

#[test]
fn null_with_its_own_word() {
    let catalog = catalog_with(|catalog| {
        catalog["words"]["minutes"] = json!({ "en": " minutes" });
        catalog["words"]["no-event"] = json!({ "en": "no event today" });
        catalog["types"][0]["answer"] = json!([{
            "text": { "en": "{event}" },
            "values": {
                "event": { "path": "event", "as": "text", "unit": "minutes", "null": "no-event" }
            }
        }]);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [r#"{ "event": null }"#, "{}", r#"{ "event": true }"#]
            .map(|response| lines_of(&catalog, response)),
        ["no event today", "not available", "not available"].map(|line| Ok(text_lines(&[line])))
    );
}
