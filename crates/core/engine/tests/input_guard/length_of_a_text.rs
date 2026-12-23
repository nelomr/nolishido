// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Length of a text".

use std::sync::{Arc, Mutex};

use nolishido_engine::{InputGuard, SecretDetector, TextRefusal};

use crate::verdict::verdict;

/// The most characters of a text that is admitted.
const LIMIT: usize = 2_000;

#[test]
fn text_at_the_limit_and_over_it() {
    let guard = InputGuard::new(vec![]);
    let verdicts = [LIMIT, LIMIT + 1].map(|characters| verdict(&guard, &"é".repeat(characters)));

    assert_eq!(
        verdicts,
        [Ok(()), Err(TextRefusal::TooLong)],
        "of {LIMIT} characters of two bytes each, and of one more"
    );
}

#[test]
fn long_text_is_not_searched() {
    let read = Arc::new(Mutex::new(Vec::new()));
    let record = Arc::clone(&read);
    let guard = InputGuard::new(vec![SecretDetector::new("sample-a", move |text| {
        record
            .lock()
            .expect("the record is free")
            .push(text.to_owned());
        false
    })]);

    let given = verdict(&guard, &"a".repeat(LIMIT + 1));

    assert_eq!(given, Err(TextRefusal::TooLong));
    let texts_read = read.lock().expect("the record is free").len();
    assert_eq!(texts_read, 0, "texts that the detector read");
}
