// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Which numbers of a JSON text are in range, whatever the reader of JSON does with them.

use super::numbers_are_in_range;

/// Where a number can be in a JSON text, written here as `N`.
const PLACES: [&str; 13] = [
    "N",
    " \t\r\nN\n ",
    r#"{"most":N}"#,
    r#"{"most" : N , "least":1}"#,
    r#"{"least":1,"most":N}"#,
    "[N]",
    "[N,1]",
    "[1,N]",
    "[ 1 , N ]",
    r#"{"a":[{"b":[[N]]}]}"#,
    r#"{"a\"":N}"#,
    r#"{"a\\":N}"#,
    r#"{"ñ日":N}"#,
];

#[test]
fn a_number_out_of_range_is_refused_wherever_it_is() {
    let no_exponent = "9".repeat(400);
    let numbers = ["1e999", "-1e999", "1E+400", &no_exponent];

    let let_through: Vec<String> = numbers
        .iter()
        .flat_map(|number| PLACES.map(|place| place.replace('N', number)))
        .filter(|text| numbers_are_in_range(text))
        .collect();

    assert!(
        let_through.is_empty(),
        "each must be refused, but these are let through: {let_through:#?}"
    );
}

#[test]
fn what_is_no_number_out_of_range_is_let_through() {
    let numbers = ["1e308", "-0", "1e-999", "0.1"]
        .iter()
        .flat_map(|number| PLACES.map(|place| place.replace('N', number)));
    let others = [
        r#""1e999""#,
        r#"{"most":"1e999"}"#,
        r#"{"1e999":1}"#,
        r#"["a\" 1e999"]"#,
        r#"["a\\","1e999"]"#,
        r#"["ñ 1e999 日"]"#,
        "[true,false,null]",
        "{}",
    ]
    .map(str::to_owned);

    let refused: Vec<String> = numbers
        .chain(others)
        .filter(|text| !numbers_are_in_range(text))
        .collect();

    assert!(
        refused.is_empty(),
        "each must be let through, but these are refused: {refused:#?}"
    );
}
