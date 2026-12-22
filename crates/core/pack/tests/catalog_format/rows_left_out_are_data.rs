// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Rows left out are data": an answer says how many rows it leaves out in an entry of its
//! own, with no wording.

use nolishido_pack::RowsFrom;
use serde_json::json;

use crate::rendered_answers::{catalog_answering, lines_of, text_lines};
use crate::seen_line::SeenLine;

#[test]
fn count_of_rows_left_out() {
    let catalog = catalog_answering(json!([
        {
            "rows": "days",
            "from": "end",
            "text": { "en": "{day}" },
            "values": { "day": { "path": ".", "as": "text" } }
        },
        { "text": { "en": "Ask at the desk for more" } }
    ]))
    .expect("the catalog is accepted");

    let mut last_ten_of_twelve = text_lines(&[
        "- 3", "- 4", "- 5", "- 6", "- 7", "- 8", "- 9", "- 10", "- 11", "- 12",
    ]);
    last_ten_of_twelve.extend([
        SeenLine::RowsLeftOut {
            shown: 10,
            total: 12,
            from: RowsFrom::End,
        },
        SeenLine::Text("Ask at the desk for more".to_owned()),
    ]);
    assert_eq!(
        [
            r#"{ "days": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12] }"#,
            r#"{ "days": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] }"#,
        ]
        .map(|response| lines_of(&catalog, response)),
        [
            Ok(last_ten_of_twelve),
            Ok(text_lines(&[
                "- 1",
                "- 2",
                "- 3",
                "- 4",
                "- 5",
                "- 6",
                "- 7",
                "- 8",
                "- 9",
                "- 10",
                "Ask at the desk for more",
            ])),
        ]
    );
}
