// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::cmp::Reverse;

use super::input_kind::is_digits;

/// A plain decimal, ordered by its value: an optional `-`, ASCII digits and an optional fraction. It
/// compares the digits themselves, so it is exact at any length.
///
/// The derived order is the one of the value: a negative number is under any other, and the one with
/// the greater magnitude is the lower.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum PlainDecimal<'a> {
    Negative(Reverse<Magnitude<'a>>),
    /// Zero, whatever its sign, or a positive number.
    NotNegative(Magnitude<'a>),
}

/// The digits of a decimal without its sign. The derived order compares the fields from the first to
/// the last: more whole digits are more, then the digits decide from the left.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Magnitude<'a> {
    whole_length: usize,
    /// Without leading zeros, so its length says which is greater.
    whole: &'a str,
    /// Without trailing zeros, so equal values have equal digits.
    fraction: &'a str,
}

impl<'a> PlainDecimal<'a> {
    /// The decimal that `text` writes; nothing when it is not a plain one.
    pub(crate) fn read(text: &'a str) -> Option<Self> {
        let (is_negative, digits) = match text.strip_prefix('-') {
            Some(digits) => (true, digits),
            None => (false, text),
        };
        let (whole, fraction) = digits.split_once('.').unwrap_or((digits, "0"));
        if !is_digits(whole) || !is_digits(fraction) {
            return None;
        }
        let magnitude = Magnitude::of(whole, fraction);
        Some(if is_negative && !magnitude.is_zero() {
            Self::Negative(Reverse(magnitude))
        } else {
            Self::NotNegative(magnitude)
        })
    }
}

impl<'a> Magnitude<'a> {
    fn of(whole: &'a str, fraction: &'a str) -> Self {
        let whole = whole.trim_start_matches('0');
        Self {
            whole_length: whole.len(),
            whole,
            fraction: fraction.trim_end_matches('0'),
        }
    }

    fn is_zero(&self) -> bool {
        self.whole.is_empty() && self.fraction.is_empty()
    }
}
