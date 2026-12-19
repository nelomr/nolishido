// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Failing host is refused" (pack-authoring, G99, G105): a signature function that throws,
//! answers asynchronously (a promise reads as `Other`) or answers a value that is not a primitive
//! boolean counts as an invalid signature; only `Boolean(true)` is valid.

use nolishido_trust::{HostAnswer, host_signature_is_valid};

#[test]
fn failing_host_is_refused() {
    let failing_answers = [
        HostAnswer::Thrown,
        HostAnswer::Boolean(false),
        HostAnswer::Bytes(vec![1]),
        HostAnswer::Other,
    ];

    for answer in &failing_answers {
        assert!(
            !host_signature_is_valid(answer),
            "expected the host answer {answer:?} to count as an invalid signature"
        );
    }
    assert!(
        host_signature_is_valid(&HostAnswer::Boolean(true)),
        "expected a primitive boolean true to count as a valid signature"
    );
}
