// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Invisible characters hide no secret".

use nolishido_engine::{InputGuard, TextRefusal};

use crate::byte_list::{bracketed, byte_numbers};
use crate::pem_text::opening_line;
use crate::verdict::{other_verdicts, read_through, verdict};
use crate::word_detector::{detector_of, guard_of_the_word};

#[test]
fn secret_with_an_invisible_character_inside() {
    let texts = [
        ("zero-width space", "try open\u{200B}sesame now".to_owned()),
        ("soft hyphen", "try open\u{AD}sesame now".to_owned()),
        ("control character", "try open\u{7}sesame now".to_owned()),
        (
            "variation selector",
            "try open\u{FE0F}sesame now".to_owned(),
        ),
        (
            "variation selector of the supplementary plane",
            "try open\u{E0100}sesame now".to_owned(),
        ),
        ("filler letter", "try open\u{3164}sesame now".to_owned()),
        ("blank", "try open\u{2800}sesame now".to_owned()),
        (
            "mark that only stacks letters",
            "try open\u{17D2}sesame now".to_owned(),
        ),
    ];

    let others = other_verdicts(&guard_of_the_word(), &texts, Err(TextRefusal::Secret));

    assert!(
        others.is_empty(),
        "expected each refused as holding a secret, got {others:?}"
    );
}

#[test]
fn key_of_a_general_form_with_an_invisible_character_inside() {
    let mut numbers = byte_numbers(32);
    numbers[31] = "2\u{200B}55".to_owned();
    let texts = [
        ("list of bytes", bracketed(&numbers)),
        ("PEM", opening_line("PRI\u{AD}VATE KEY")),
    ];

    let others = other_verdicts(&InputGuard::new(vec![]), &texts, Err(TextRefusal::Secret));

    assert!(
        others.is_empty(),
        "expected each refused as holding a secret, got {others:?}"
    );
}

#[test]
fn secret_that_holds_an_invisible_character_of_its_own() {
    let guard = InputGuard::new(vec![detector_of("sample-a", "open\u{200B}sesame")]);

    assert_eq!(
        verdict(&guard, "try open\u{200B}sesame now"),
        Err(TextRefusal::Secret),
        "the text is searched as it was written too"
    );
}

#[test]
fn invisible_character_with_no_secret() {
    let question = "Where is Du\u{200B}ne?";

    assert_eq!(
        read_through(&guard_of_the_word(), question).as_deref(),
        Ok(question)
    );
}

#[test]
fn white_space_between_two_words_makes_no_secret_of_them() {
    let question = "Is it open\nsesame\u{200B} seeds?";

    assert_eq!(
        verdict(&guard_of_the_word(), question),
        Ok(()),
        "a line break is a control character and white space, so it stays"
    );
}
