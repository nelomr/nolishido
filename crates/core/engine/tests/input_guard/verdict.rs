// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a guard says of a text, in a form that tests compare.

use nolishido_engine::{InputGuard, TextRefusal};

/// What is read from `text` once `guard` admits it, or its refusal.
pub fn read_through(guard: &InputGuard, text: &str) -> Result<String, TextRefusal> {
    guard
        .admit(text)
        .map(|admitted| admitted.as_str().to_owned())
}

/// The verdict of `guard` on `text`, without the text.
pub fn verdict(guard: &InputGuard, text: &str) -> Result<(), TextRefusal> {
    guard.admit(text).map(|_| ())
}

/// The named `texts` whose verdict is not `expected`, each with the verdict it got.
pub fn other_verdicts<'n>(
    guard: &InputGuard,
    texts: &[(&'n str, String)],
    expected: Result<(), TextRefusal>,
) -> Vec<(&'n str, Result<(), TextRefusal>)> {
    texts
        .iter()
        .map(|(name, text)| (*name, verdict(guard, text)))
        .filter(|(_, given)| *given != expected)
        .collect()
}
