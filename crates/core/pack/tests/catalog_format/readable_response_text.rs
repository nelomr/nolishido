// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirements "Readable response" and "Bounded readable response": the JSON of a response for people to
//! read, with a member or an item in each line, that reads back as the same values and has a limit.

use nolishido_pack::readable_response;
use serde_json::{Value, json};

/// The readable text of `response`, or the code of its refusal.
fn readable(response: &str) -> Result<String, &'static str> {
    readable_response(response.as_bytes()).map_err(|error| error.code())
}

#[test]
fn response_with_several_levels() {
    let lines = [
        "{",
        r#"  "a": {"#,
        r#"    "c": 1000,"#,
        r#"    "d": null"#,
        "  },",
        r#"  "b": ["#,
        "    1,",
        r#"    "x""#,
        "  ],",
        r#"  "e": [],"#,
        r#"  "f": {}"#,
        "}",
    ];

    assert_eq!(
        readable(r#"{"b":[1,"x"],"a":{"d":null,"c":1e3},"e":[],"f":{}}"#),
        Ok(lines.join("\n"))
    );
}

#[test]
fn response_that_tries_to_fake_a_member() {
    let response = json!({ "note": "x\",\n\"ok\\\u{202E}", "due\non": true });
    let lines = [
        "{",
        r#"  "due\non": true,"#,
        r#"  "note": "x\",\n\"ok\\\u202e""#,
        "}",
    ];

    assert_eq!(readable(&response.to_string()), Ok(lines.join("\n")));
}

#[test]
fn white_space_and_numbers_of_a_response() {
    let lines = [
        "[",
        r#"  "a\u000d\nb\t","#,
        "  12345678901234567168,",
        "  12345678901234567000",
        "]",
    ];

    assert_eq!(
        readable(r#"["a\r\nb\t", 12345678901234567168, 12345678901234567168.0]"#),
        Ok(lines.join("\n"))
    );
}

#[test]
fn response_that_cannot_be_read() {
    let zeros = json!(vec![0; 100_000]).to_string();

    assert_eq!(
        ["not JSON", r#"{ "open": true, "open": false }"#, &zeros].map(readable),
        [
            Err("Preview.Response"),
            Err("Preview.Response"),
            Err("Preview.Limit"),
        ]
    );
}

#[test]
fn escapes_of_a_name_and_of_a_text() {
    // An answer prints a carriage return and its line feed as one space; here each one is kept.
    let hidden = "a\r\nb\tc\u{7F}\u{A0}\u{E0001}é/";
    let response = json!({ hidden: hidden });

    let escaped = r#""a\u000d\nb\tc\u007f\u00a0\udb40\udc01é/""#;
    assert_eq!(
        readable(&response.to_string()),
        Ok(format!("{{\n  {escaped}: {escaped}\n}}"))
    );
}

#[test]
fn texts_and_integers_read_back_the_same() {
    let response = json!({
        "a\"b\\": ["\\u202e", "\u{202E}", "\r\n", "\r", "\n", "\t", "\u{2028}", "\u{E0001}", "\u{1F4DA}", ""],
        "{": [18_446_744_073_709_551_615_u64, -9_223_372_036_854_775_808_i64, 9_007_199_254_740_993_u64],
        "": [[], {}, [[true]], { "\u{FE0F}": false }]
    });

    let text = readable(&response.to_string());
    assert_eq!(
        text.map(|text| serde_json::from_str::<Value>(&text).ok()),
        Ok(Some(response))
    );
}

#[test]
fn numbers_read_back_as_the_same_doubles() {
    let response = "[1e3, 0.1, -0.0, 1e21, 5e-324, 1.7976931348623157e308, 5.960464477539063e-8, \
                    12345678901234567168.0, 9223372036854775809.5]";
    let doubles = |text: &str| -> Option<Vec<u64>> {
        let numbers: Vec<f64> = serde_json::from_str(text).ok()?;
        Some(numbers.into_iter().map(f64::to_bits).collect())
    };

    let text = readable(response);
    assert_eq!(text.map(|text| doubles(&text)), Ok(doubles(response)));
}

#[test]
fn bytes_of_a_readable_response_up_to_the_limit() {
    let hidden = "\u{202E}".repeat(699_050);

    // Only the length of the text, so that a failure does not print it.
    assert_eq!(
        ["aa", "aaa"].map(|letters| {
            readable(&json!(format!("{hidden}{letters}")).to_string()).map(|text| text.len())
        }),
        [Ok(4_194_304), Err("Preview.Limit")]
    );
}

#[test]
fn every_byte_of_a_readable_response_counts() {
    let nested = format!("{}{}{}", "[".repeat(120), "0,".repeat(20_000), "0");
    for (case, response) in [
        (
            "the digits of a number",
            json!(vec![1e300; 20_000]).to_string(),
        ),
        (
            "the spaces before a line",
            format!("{nested}{}", "]".repeat(120)),
        ),
        (
            "the name of a member",
            json!({ "a".repeat(4_194_304): 0 }).to_string(),
        ),
    ] {
        assert_eq!(
            readable(&response).map(|text| text.len()),
            Err("Preview.Limit"),
            "{case}"
        );
    }
}
