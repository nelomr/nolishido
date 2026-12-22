// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Names from a table": a name prints the text its table gives for it, or for its first
//! part, and as received when the table lacks it.

use serde_json::json;

use crate::rendered_answers::{catalog_with, lines_of, text_lines};

#[test]
fn known_and_unknown_names() {
    let catalog = catalog_with(|catalog| {
        catalog["tables"] = json!({ "desks": { "B1": { "en": "Main desk" } } });
        catalog["types"][0]["answer"] = json!([{
            "text": { "en": "{desk}" },
            "values": { "desk": { "path": "desk", "as": "name", "table": "desks" } }
        }]);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [r#"{ "desk": "B1" }"#, r#"{ "desk": "B_2" }"#]
            .map(|response| lines_of(&catalog, response)),
        ["Main desk", "B_2"].map(|line| Ok(text_lines(&[line])))
    );
}

#[test]
fn only_the_first_part_is_looked_up() {
    let catalog = catalog_with(|catalog| {
        catalog["tables"] = json!({ "desks": { "B1": { "en": "Main desk" } } });
        catalog["types"][0]["answer"] = json!([{
            "text": { "en": "{place}" },
            "values": {
                "place": { "path": "place", "as": "name", "table": "desks", "before": "." }
            }
        }]);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        lines_of(&catalog, r#"{ "place": "B1.shelf.4" }"#),
        Ok(text_lines(&["Main desk.shelf.4"]))
    );
}
