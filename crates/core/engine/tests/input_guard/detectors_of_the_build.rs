// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Detectors of the build".

use std::collections::BTreeSet;

use nolishido_engine::{InputGuard, TextRefusal};

use crate::verdict::verdict;
use crate::word_detector::{SECRET_WORD, detector_of};

#[test]
fn one_detector_of_two_finds_a_secret() {
    let guard = InputGuard::new(vec![
        detector_of("sample-a", "abracadabra"),
        detector_of("sample-b", SECRET_WORD),
    ]);

    assert_eq!(
        verdict(&guard, "try opensesame now"),
        Err(TextRefusal::Secret)
    );
}

#[test]
fn guard_lists_its_detectors() {
    let with_two = InputGuard::new(vec![
        detector_of("sample-a", SECRET_WORD),
        detector_of("sample-b", SECRET_WORD),
    ]);
    let with_none = InputGuard::new(vec![]);

    assert_eq!(
        with_two.module_ids().collect::<BTreeSet<_>>(),
        BTreeSet::from(["sample-a", "sample-b"])
    );
    assert_eq!(with_none.module_ids().count(), 0);
}
