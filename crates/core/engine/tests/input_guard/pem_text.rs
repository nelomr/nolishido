// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Texts in PEM form, joined from parts.

const DASHES: &str = "-----";

/// The opening line of a PEM text with `label`.
pub fn opening_line(label: &str) -> String {
    format!("{DASHES}BEGIN {label}{DASHES}")
}

/// The opening line of a PEM text with `label`, cut right after the label.
pub fn cut_opening_line(label: &str) -> String {
    format!("{DASHES}BEGIN {label}")
}

/// A PEM text with `label`, its lines joined by `line_end`. Its content is filler.
pub fn pem_text(label: &str, line_end: &str) -> String {
    let content = "A".repeat(64);
    let closing_line = format!("{DASHES}END {label}{DASHES}");
    [opening_line(label), content, closing_line].join(line_end)
}
