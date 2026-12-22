// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Groups": a group prints its own template when its member has a value, and one word for
//! the whole of it otherwise.

use serde_json::{Value, json};

use crate::rendered_answers::{catalog_with, lines_of, text_lines};

/// Makes the answer the value and the unit of a loan, as a group on the value.
fn answer_with_a_loan(catalog: &mut Value) {
    catalog["words"]["no-limit"] = json!({ "en": "no limit" });
    catalog["types"][0]["answer"] = json!([{
        "text": { "en": "{loan}" },
        "values": {
            "loan": {
                "path": "loan.value",
                "as": "group",
                "null": "no-limit",
                "text": { "en": "{value} {unit}" },
                "values": {
                    "value": { "path": "loan.value", "as": "text" },
                    "unit": { "path": "loan.unit", "as": "text" }
                }
            }
        }
    }]);
}

#[test]
fn group_present_and_absent() {
    let one_path = catalog_with(answer_with_a_loan).expect("the catalog is accepted");
    let two_paths = catalog_with(|catalog| {
        answer_with_a_loan(catalog);
        catalog["types"][0]["answer"][0]["values"]["loan"]["else"] = json!("loan.promise");
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [
            (&one_path, r#"{ "loan": { "value": 5, "unit": "days" } }"#),
            (
                &one_path,
                r#"{ "loan": { "value": null, "unit": "days" } }"#
            ),
            (&one_path, "{}"),
            (&one_path, r#"{ "loan": null }"#),
            (&one_path, r#"{ "loan": { "value": [], "unit": "days" } }"#),
            (
                &two_paths,
                r#"{ "loan": { "promise": 7, "unit": "days" } }"#
            ),
        ]
        .map(|(catalog, response)| lines_of(catalog, response)),
        [
            "5 days",
            "no limit",
            "not available",
            "not available",
            "not available days",
            "not available days",
        ]
        .map(|line| Ok(text_lines(&[line])))
    );
}
