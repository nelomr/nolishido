// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Amount is an exact text": which amounts are given, with the characters received, and which ones
//! leave their entry out.

use crate::challenge_text::{challenge_of, entry_with, header_of};
use crate::read_challenge::read_each;

#[test]
fn amounts() {
    let longest = "9".repeat(78);
    let too_long = "9".repeat(79);
    let good = ["0", "10000", "10.5", "10.50", "0.01", longest.as_str()];
    let bad = [
        "",
        "-1",
        "+1",
        "1e3",
        ".5",
        "5.",
        "1.2.3",
        "007",
        "01.5",
        "1,000",
        " 1",
        "\u{661}",
        too_long.as_str(),
    ];
    let mut entries: Vec<String> = good
        .iter()
        .chain(&bad)
        .map(|amount| entry_with("amount", &format!(r#""{amount}""#)))
        .collect();
    entries.push(entry_with("amount", "10000"));

    let amounts = read_each(&header_of(challenge_of(&entries)), |entry| {
        entry.amount().as_str().to_owned()
    });

    assert_eq!(amounts, Ok(good.map(str::to_owned).to_vec()));
}
