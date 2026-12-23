// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The entry of the log and the allowance of one run of the app.

use super::*;

const NAME: &str = "TypeError";
const SOURCE: &str = "vue-1";
const AT: &str = "index-BX3kQ1.js:1:20431";

/// The entries of three reports that have `value` in one place each: the kind, the source, the place.
fn entries_with(value: &str) -> [String; 3] {
    [
        log_entry(value, SOURCE, AT),
        log_entry(NAME, value, AT),
        log_entry(NAME, SOURCE, value),
    ]
}

/// What those entries are when `value` is written as `written`.
fn entries_that_say(written: &str) -> [String; 3] {
    [
        format!("ui error name={written} source={SOURCE} at={AT}"),
        format!("ui error name={NAME} source={written} at={AT}"),
        format!("ui error name={NAME} source={SOURCE} at={written}"),
    ]
}

#[test]
fn report_with_characters_or_a_length_it_cannot_have() {
    assert_eq!(
        log_entry("Type\nError", SOURCE, AT),
        "ui error name=unknown source=vue-1 at=index-BX3kQ1.js:1:20431"
    );
    assert_eq!(
        log_entry(NAME, SOURCE, &"a".repeat(129)),
        "ui error name=TypeError source=vue-1 at=unknown"
    );
    assert_eq!(
        log_entry(NAME, "", AT),
        "ui error name=TypeError source=unknown at=index-BX3kQ1.js:1:20431"
    );
}

#[test]
fn report_with_a_length_it_cannot_have() {
    let [name, source, at] = [64, 32, 128].map(|limit| "a".repeat(limit));
    assert_eq!(
        log_entry(&name, &source, &at),
        format!("ui error name={name} source={source} at={at}"),
        "each value at its limit"
    );

    let [name, source, at] = [65, 33, 129].map(|over| "a".repeat(over));
    assert_eq!(
        log_entry(&name, &source, &at),
        "ui error name=unknown source=unknown at=unknown",
        "each value one character over its limit"
    );

    assert_eq!(entries_with(""), entries_that_say("unknown"), "empty");
}

#[test]
fn report_with_characters_it_cannot_have() {
    let every_character = "azAZ09._-:$";
    assert_eq!(
        entries_with(every_character),
        entries_that_say(every_character),
        "every kind of character that a value may have"
    );

    let line_ends = ['\n', '\r', '\u{b}', '\u{c}', '\u{85}', '\u{2028}'];
    let controls = ['\0', '\t', '\u{1b}', '\u{7f}'];
    let signs = [' ', '=', '/', '\\', '"', '%', '{', '@', '[', '`', ';'];
    let letters_and_digits_of_other_scripts = ['é', 'ñ', 'Я', '\u{ff21}', '\u{663}'];
    for character in line_ends
        .into_iter()
        .chain(controls)
        .chain(signs)
        .chain(letters_and_digits_of_other_scripts)
    {
        for value in [
            format!("{character}Error"),
            format!("Type{character}Error"),
            format!("Type{character}"),
        ] {
            assert_eq!(
                entries_with(&value),
                entries_that_say("unknown"),
                "{value:?}"
            );
        }
    }
}

#[test]
fn more_reports_than_the_limit() {
    let allowance = ReportAllowance::new();

    let turns: Vec<ReportTurn> = (0..150).map(|_| allowance.take()).collect();

    let expected: Vec<ReportTurn> = (1..=150)
        .map(|number| match number {
            1..=99 => ReportTurn::Within,
            100 => ReportTurn::Last,
            _ => ReportTurn::Over,
        })
        .collect();
    assert_eq!(turns, expected);
}

#[test]
fn more_reports_than_can_be_counted_do_not_start_the_count_again() {
    let allowance = ReportAllowance(AtomicU32::new(u32::MAX));

    assert_eq!(
        [allowance.take(), allowance.take()],
        [ReportTurn::Over, ReportTurn::Over]
    );
}
