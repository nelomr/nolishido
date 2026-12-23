// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

const DASHES: &str = "-----";
const OPENING: &str = "-----BEGIN";

/// Whether a line of `text` opens a private key in PEM form, of any algorithm, or in that of PGP. The label
/// ends at the dashes that close it, or at the end of the line when it has none.
///
/// It is linear in the length of `text`: the parts after each opening do not overlap.
pub(super) fn opens_a_private_key(text: &str) -> bool {
    text.lines()
        .flat_map(|line| line.split(OPENING).skip(1))
        .filter_map(|opened| opened.split(DASHES).next())
        .any(is_private_label)
}

/// Whether `label` holds `PRIVATE` and, after it, `KEY`. A copy may have changed the space between them.
fn is_private_label(label: &str) -> bool {
    label
        .split_once("PRIVATE")
        .is_some_and(|(_, after)| after.contains("KEY"))
}
