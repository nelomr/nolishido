// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;

use super::X402Error;

/// The most characters of an amount: the digits of the largest number of 256 bits.
const LONGEST_AMOUNT: usize = 78;

/// How much a way to pay asks, as the exact text received, with the escapes of JSON read.
///
/// It does not say its unit: only the scheme and the network of its entry do. `10` can be ten of the smallest
/// units of an asset or ten whole ones. It has no arithmetic and no equality: `10.5` and `10.50` are two texts.
pub struct Amount(String);

impl Amount {
    /// The amount that `text` writes, refused when it is not a whole number with no zero before it, or that and
    /// a point and more digits, or when it is longer than [`LONGEST_AMOUNT`].
    pub(crate) fn checked(text: String) -> Result<Self, X402Error> {
        if text.len() <= LONGEST_AMOUNT && is_exact_number(&text) {
            Ok(Self(text))
        } else {
            Err(X402Error::MemberRefused)
        }
    }

    /// The text, with the escapes of JSON read; the message of the payment keeps them.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Says the text.
impl fmt::Debug for Amount {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("Amount").field(&self.0).finish()
    }
}

/// Whether `text` is a whole number, or one with a point and more digits.
fn is_exact_number(text: &str) -> bool {
    text.split_once('.')
        .map_or(is_whole_number(text), |(whole, decimals)| {
            is_whole_number(whole) && has_only_digits(decimals)
        })
}

/// Whether `text` is a whole number with no sign and no zero before it.
fn is_whole_number(text: &str) -> bool {
    has_only_digits(text) && (text == "0" || !text.starts_with('0'))
}

/// Whether `text` has one ASCII digit or more, and nothing else.
fn has_only_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}
