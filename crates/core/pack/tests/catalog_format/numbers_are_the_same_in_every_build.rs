// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a response says does not depend on the features of `serde_json` that another crate of the build
//! turns on: run with `--features serde_json/arbitrary_precision` too.

use nolishido_pack::readable_response;

fn readable(response: &str) -> Result<String, &'static str> {
    readable_response(response.as_bytes()).map_err(|error| error.code())
}

#[test]
fn a_decimal_counts_as_one_value() {
    // The list is one more value.
    let list_of = |last: &str, before: usize| format!("[{}{last}]", "0.5,".repeat(before));

    assert_eq!(
        [
            list_of("0.5", 99_998),
            list_of("0.5", 99_999),
            // A number that is refused is refused before it counts.
            list_of("1e400", 99_999),
            // An object counts before a fault in its first name.
            list_of("{0", 99_999),
        ]
        .map(|response| readable(&response).map(|text| text.lines().count())),
        [
            Ok(100_001),
            Err("Preview.Limit"),
            Err("Preview.Response"),
            Err("Preview.Limit"),
        ]
    );
}

#[test]
fn object_with_the_name_that_serde_json_gives_a_number_is_an_object() {
    let object = |value: &str| format!("{{\n  \"$serde_json::private::Number\": {value}\n}}");

    assert_eq!(
        ["\"5\"", "5", "0.5", "null"].map(|value| readable(&object(value))),
        ["\"5\"", "5", "0.5", "null"].map(|value| Ok(object(value)))
    );
}

#[test]
fn number_alone() {
    assert_eq!(
        [
            "1.50",
            "-1.5E+1",
            "-0",
            "-0.0",
            "18446744073709551616",
            "-9223372036854775809",
            "1e-400",
            "-1e400",
            "1.",
            "-"
        ]
        .map(readable),
        [
            Ok("1.5".to_owned()),
            Ok("-15".to_owned()),
            Ok("-0".to_owned()),
            Ok("-0".to_owned()),
            Ok("18446744073709552000".to_owned()),
            Ok("-9223372036854776000".to_owned()),
            Ok("0".to_owned()),
            Err("Preview.Response"),
            Err("Preview.Response"),
            Err("Preview.Response"),
        ]
    );
}
