// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Detectors that know one word as a secret.

use nolishido_engine::{InputGuard, SecretDetector};

/// The word that is a secret in these tests.
pub const SECRET_WORD: &str = "opensesame";

/// The detector of `module_id` that knows `secret`, wherever it is in a text.
pub fn detector_of(module_id: &str, secret: &'static str) -> SecretDetector {
    SecretDetector::new(module_id, move |text| text.contains(secret))
}

/// A guard whose one detector knows [`SECRET_WORD`].
pub fn guard_of_the_word() -> InputGuard {
    InputGuard::new(vec![detector_of("sample-a", SECRET_WORD)])
}
