// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Only admitted text is read". That unjudged text cannot be passed off as admitted is an
//! example that does not compile, in the documentation of `AdmittedText`.

use nolishido_engine::InputGuard;

use crate::verdict::read_through;

#[test]
fn text_that_passes_is_given_as_it_was_written() {
    let question = " Where is \"Dune\"? ";

    assert_eq!(
        read_through(&InputGuard::new(vec![]), question).as_deref(),
        Ok(question)
    );
}
