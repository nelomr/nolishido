// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "A refusal tells nothing of the text".

use nolishido_engine::{InputGuard, TextRefusal};

use crate::word_detector::guard_of_the_word;

/// The `parts` that `printed` holds, whatever their case.
fn parts_shown<'p>(printed: &str, parts: &[&'p str]) -> Vec<&'p str> {
    let printed = printed.to_lowercase();
    parts
        .iter()
        .copied()
        .filter(|part| printed.contains(&part.to_lowercase()))
        .collect()
}

#[test]
fn refusal_printed_for_a_developer() {
    let refusal = guard_of_the_word().admit("try opensesame now").err();
    assert_eq!(refusal, Some(TextRefusal::Secret));

    let printed = refusal.map(|refusal| format!("{refusal} {refusal:?}"));

    let shown = parts_shown(
        &printed.unwrap_or_default(),
        &["try", "opensesame", "now", "sample-a"],
    );
    assert!(
        shown.is_empty(),
        "the refusal shows {shown:?} of the text or its detector"
    );
}

#[test]
fn admitted_text_printed_for_a_developer() {
    let guard = InputGuard::new(vec![]);

    let printed = guard
        .admit("Where is Dune?")
        .map(|admitted| format!("{admitted:?}"));

    assert_eq!(printed.as_deref(), Ok("AdmittedText { .. }"));
}
