// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Characters that turn the direction of a text".

use nolishido_engine::{InputGuard, TextRefusal};

use crate::verdict::{other_verdicts, verdict};
use crate::word_detector::guard_of_the_word;

/// The characters with the property `Bidi_Control` in Unicode 17.0, in order.
const BIDI_CONTROLS: [char; 12] = [
    '\u{061C}', '\u{200E}', '\u{200F}', '\u{202A}', '\u{202B}', '\u{202C}', '\u{202D}', '\u{202E}',
    '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}',
];

#[test]
fn only_the_characters_that_turn_the_direction_are_refused() {
    let guard = InputGuard::new(vec![]);

    let refused: Vec<(char, TextRefusal)> = ('\0'..=char::MAX)
        .filter_map(|character| {
            verdict(&guard, &format!("Is 1{character}2?"))
                .err()
                .map(|refusal| (character, refusal))
        })
        .collect();

    assert_eq!(
        refused,
        BIDI_CONTROLS.map(|character| (character, TextRefusal::DirectionControl))
    );
}

#[test]
fn secret_and_a_character_that_turns_the_direction() {
    let texts = [
        ("after the secret", "try opensesame \u{202E}now".to_owned()),
        ("inside the secret", "try open\u{202E}sesame now".to_owned()),
    ];

    let others = other_verdicts(&guard_of_the_word(), &texts, Err(TextRefusal::Secret));

    assert!(
        others.is_empty(),
        "expected each refused as holding a secret, got {others:?}"
    );
}

#[test]
fn long_text_with_a_character_that_turns_the_direction() {
    let text = format!("{}\u{202E}", "a".repeat(2_000));

    assert_eq!(
        verdict(&InputGuard::new(vec![]), &text),
        Err(TextRefusal::TooLong)
    );
}
