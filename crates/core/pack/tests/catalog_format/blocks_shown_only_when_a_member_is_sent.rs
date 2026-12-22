// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Blocks shown only when a member is sent": a block with `if_present` depends on that
//! member being there, whatever its value.

use serde_json::json;

use crate::rendered_answers::{catalog_answering, lines_of, text_lines};

#[test]
fn optional_block() {
    let catalog = catalog_answering(json!([
        { "text": { "en": "Central branch" } },
        { "if_present": "events", "text": { "en": "Events:" } },
        {
            "if_present": "events",
            "rows": "events",
            "text": { "en": "{event}" },
            "values": { "event": { "path": ".", "as": "text" } }
        }
    ]))
    .expect("the catalog is accepted");

    assert_eq!(
        ["{}", r#"{ "events": null }"#].map(|response| lines_of(&catalog, response)),
        [
            Ok(text_lines(&["Central branch"])),
            Ok(text_lines(&["Central branch", "Events:", "not available"])),
        ]
    );
}
