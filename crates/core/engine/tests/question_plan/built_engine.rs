// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Engines of these tests: a detector that knows one word as a secret, a check that knows the right last
//! digit of an ISBN and denies floor 13, and records of what each was asked.

use std::sync::{Arc, Mutex, PoisonError};

use nolishido_engine::{Engine, InputGuard, SecretDetector, ValueCheck};

/// The word that is a secret in these tests.
pub const SECRET_WORD: &str = "opensesame";

/// The texts that a detector or a check was asked about, in order; those of a check with the kind before.
#[derive(Clone, Default)]
pub struct AskedTexts(Arc<Mutex<Vec<String>>>);

impl AskedTexts {
    fn push(&self, text: String) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(text);
    }

    pub fn list(&self) -> Vec<String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// The detector of `module`, which knows [`SECRET_WORD`] wherever it is in a text and writes in `asked` each
/// text it is given.
pub fn recorded_detector(module: &str, asked: &AskedTexts) -> SecretDetector {
    let asked = asked.clone();
    SecretDetector::new(module, move |text| {
        asked.push(text.to_owned());
        text.contains(SECRET_WORD)
    })
}

/// The check of `module`, which denies an `isbn` with a wrong last digit and the `floor` `13`, and writes in
/// `asked` each kind and text it is given.
pub fn recorded_check(module: &str, asked: &AskedTexts) -> ValueCheck {
    let asked = asked.clone();
    ValueCheck::new(module, move |kind, text| {
        asked.push(format!("{kind} {text}"));
        match kind {
            "isbn" => has_right_last_digit(text),
            "floor" => text != "13",
            _ => true,
        }
    })
}

/// Whether the digits of `isbn`, each times 10, 9 and so on to 1, add up to a multiple of 11.
fn has_right_last_digit(isbn: &str) -> bool {
    let sum: u32 = isbn
        .chars()
        .filter_map(|digit| digit.to_digit(10))
        .zip((1..=10).rev())
        .map(|(digit, weight)| digit * weight)
        .sum();
    sum.is_multiple_of(11)
}

/// An engine with the detector and the check of `sample-module`.
pub fn sample_engine() -> Engine {
    engine_that_records_its_checks(&AskedTexts::default())
}

/// As [`sample_engine`], with what the check is asked written in `asked`.
pub fn engine_that_records_its_checks(asked: &AskedTexts) -> Engine {
    let detector = recorded_detector("sample-module", &AskedTexts::default());
    Engine::new(
        InputGuard::new(vec![detector]),
        vec![recorded_check("sample-module", asked)],
    )
}
