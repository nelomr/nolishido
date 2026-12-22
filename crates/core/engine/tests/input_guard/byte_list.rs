// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Lists of numbers as tools write the bytes of a private key.

/// `count` numbers spread from 0 to 255, both included.
pub fn byte_numbers(count: i32) -> Vec<String> {
    spread_from(0, count)
}

/// `count` numbers spread from -128 to 127, both included.
pub fn signed_byte_numbers(count: i32) -> Vec<String> {
    spread_from(-128, count)
}

fn spread_from(lowest: i32, count: i32) -> Vec<String> {
    (0..count)
        .map(|index| (lowest + index * 255 / (count - 1)).to_string())
        .collect()
}

/// `numbers` as the members of an object, each named by its index, with `colon` between both.
pub fn indexed(numbers: &[String], colon: &str) -> String {
    let members: Vec<String> = numbers
        .iter()
        .enumerate()
        .map(|(index, number)| format!("\"{index}\"{colon}{number}"))
        .collect();
    format!("{{{}}}", members.join(","))
}

/// The list of `numbers` in square brackets.
pub fn bracketed(numbers: &[String]) -> String {
    format!("[{}]", numbers.join(", "))
}
