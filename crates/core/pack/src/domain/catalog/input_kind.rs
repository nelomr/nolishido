// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

use super::name_check::names_in;
use super::{LanguageText, ValuePattern};

/// The most characters of a value.
const LONGEST_VALUE: usize = 1_024;

/// A kind of input: the form of its values and what a person reads about them.
#[derive(Debug)]
pub(crate) struct InputKind {
    pub(crate) form: KindForm,
    pub(crate) hint: LanguageText,
    pub(crate) example: Option<String>,
    /// The value each alias name stands for.
    pub(crate) aliases: BTreeMap<String, String>,
}

/// The form of the values a kind accepts.
#[derive(Debug)]
pub(crate) enum KindForm {
    /// A text the pattern matches whole.
    Pattern(ValuePattern),
    /// One of the listed values.
    Choice(Vec<String>),
    /// A whole number from `min` to `max`.
    Integer { min: u64, max: u64 },
    /// Digits, with a fraction or without.
    Decimal,
}

impl InputKind {
    /// Whether `value`, as written, is a value of this kind. An alias name is one only when the form
    /// itself takes it.
    pub(crate) fn accepts(&self, value: &str) -> bool {
        self.accepted_values().contains(value)
    }

    /// The values of this kind, to look up many of them.
    pub(crate) fn accepted_values(&self) -> AcceptedValues<'_> {
        match &self.form {
            KindForm::Pattern(pattern) => AcceptedValues::Pattern(pattern),
            KindForm::Choice(values) => {
                AcceptedValues::Choice(names_in(values.iter().map(String::as_str)))
            }
            KindForm::Integer { min, max } => AcceptedValues::Integer(*min..=*max),
            KindForm::Decimal => AcceptedValues::Decimal,
        }
    }
}

/// The values a kind accepts, its choices in a set.
pub(crate) enum AcceptedValues<'a> {
    Pattern(&'a ValuePattern),
    Choice(BTreeSet<&'a str>),
    Integer(RangeInclusive<u64>),
    Decimal,
}

impl AcceptedValues<'_> {
    pub(crate) fn contains(&self, value: &str) -> bool {
        (1..=LONGEST_VALUE).contains(&value.chars().count()) && self.fits_form(value)
    }

    fn fits_form(&self, value: &str) -> bool {
        match self {
            Self::Pattern(pattern) => pattern.matches(value),
            Self::Choice(values) => values.contains(value),
            Self::Integer(range) => {
                is_digits(value) && value.parse().is_ok_and(|number| range.contains(&number))
            }
            Self::Decimal => value.split_once('.').map_or_else(
                || is_digits(value),
                |(whole, fraction)| is_digits(whole) && is_digits(fraction),
            ),
        }
    }
}

/// Whether `text` is one or more ASCII digits.
pub(crate) fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}
