// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::{BTreeMap, BTreeSet};
use std::mem;

use regex_lite::Regex;

use super::{LanguageText, ValuePattern};

/// The most characters of a value.
const LONGEST_VALUE: usize = 1_024;

/// A kind of input: the form of its values and what a person reads about them.
#[derive(Debug)]
pub(crate) struct InputKind {
    pub(crate) form: KindForm,
    pub(crate) hint: LanguageText,
    /// More about a value, for who asks to read it.
    pub(crate) help: Option<LanguageText>,
    pub(crate) example: Option<String>,
    /// The value each alias name stands for.
    pub(crate) aliases: BTreeMap<String, String>,
    /// As `aliases`, by the name in ASCII lower case. Empty until it is made ready.
    pub(crate) ready_aliases: BTreeMap<String, String>,
    /// Whether its values are numbers. False until the example is judged.
    pub(crate) takes_numbers: bool,
}

/// The form of the values a kind accepts.
#[derive(Debug)]
pub(crate) enum KindForm {
    /// A text the pattern matches whole.
    Pattern(ValuePattern),
    /// One of the listed values.
    Choice(ChoiceValues),
    /// A whole number from `min` to `max`.
    Integer { min: u64, max: u64 },
    /// Digits, with a fraction or without.
    Decimal,
}

/// The values a form takes when the case of ASCII letters is ignored.
pub(crate) enum ValuesInAnyCase {
    /// Those a pattern that ignores the case matches whole.
    Pattern(Regex),
    /// Those of a choice, here in ASCII lower case.
    Choice(BTreeSet<String>),
    /// Numbers, which have no letter: none but those the form takes as written.
    Number,
}

/// The values of a choice. It takes none until they are ready.
#[derive(Debug)]
pub(crate) struct ChoiceValues {
    listed: Vec<String>,
    ready: BTreeSet<String>,
}

impl ChoiceValues {
    /// The values `listed`, not ready yet.
    pub(crate) fn new(listed: Vec<String>) -> Self {
        Self {
            listed,
            ready: BTreeSet::new(),
        }
    }

    /// The values as listed; none once they are ready.
    pub(crate) fn listed(&self) -> &[String] {
        &self.listed
    }

    /// Moves the values to the set they are looked up in, up to the first one listed before, whose index
    /// it gives.
    pub(crate) fn make_ready(&mut self) -> Option<usize> {
        mem::take(&mut self.listed)
            .into_iter()
            .position(|value| !self.ready.insert(value))
    }

    /// The values that are ready, in ASCII lower case.
    fn in_lower_case(&self) -> BTreeSet<String> {
        let mut values = BTreeSet::new();
        values.extend(self.ready.iter().map(|value| value.to_ascii_lowercase()));
        values
    }
}

impl InputKind {
    /// Readies the alias names to be looked up; says whether no two are the same ignoring ASCII case.
    pub(crate) fn make_aliases_ready(&mut self) -> bool {
        self.aliases.iter().all(|(name, target)| {
            self.ready_aliases
                .insert(name.to_ascii_lowercase(), target.clone())
                .is_none()
        })
    }

    /// Whether `value`, as written, is a value of this kind. An alias name is one only when the form
    /// itself takes it.
    pub(crate) fn accepts(&self, value: &str) -> bool {
        (1..=LONGEST_VALUE).contains(&value.chars().count()) && self.form.takes(value)
    }

    /// The value of this kind that `text` stands for: itself when it is one, else the target of the alias
    /// name it is, ignoring ASCII case.
    pub(crate) fn value_of<'v>(&'v self, text: &'v str) -> Option<&'v str> {
        if self.accepts(text) {
            return Some(text);
        }
        self.ready_aliases
            .get(text.to_ascii_lowercase().as_str())
            .map(String::as_str)
    }

    /// Whether the example, when there is one, is a value of this kind or one of its alias names. It leaves
    /// `takes_numbers` worked out: a pattern is told by its example, or by the value that the example stands
    /// for.
    pub(crate) fn judge_example(&mut self) -> bool {
        let example = self.example.as_deref();
        let value = example.and_then(|example| self.value_of(example));
        let takes_numbers = match self.form {
            KindForm::Integer { .. } | KindForm::Decimal => true,
            KindForm::Choice(_) => false,
            KindForm::Pattern(_) => example.is_some_and(is_number) || value.is_some_and(is_number),
        };
        let fits = example.is_none() || value.is_some();
        self.takes_numbers = takes_numbers;
        fits
    }
}

impl ValuesInAnyCase {
    /// Whether `name`, in this case or in another, is one of these values.
    pub(crate) fn hold(&self, name: &str) -> bool {
        match self {
            Self::Pattern(pattern) => pattern.is_match(name),
            Self::Choice(values) => values.contains(&name.to_ascii_lowercase()),
            Self::Number => false,
        }
    }
}

impl KindForm {
    /// The values this form takes when the case of ASCII letters is ignored, to look up many names in;
    /// nothing when its pattern does not compile so.
    pub(crate) fn in_any_case(&self) -> Option<ValuesInAnyCase> {
        match self {
            Self::Pattern(pattern) => pattern.in_any_case().map(ValuesInAnyCase::Pattern),
            Self::Choice(values) => Some(ValuesInAnyCase::Choice(values.in_lower_case())),
            Self::Integer { .. } | Self::Decimal => Some(ValuesInAnyCase::Number),
        }
    }

    fn takes(&self, value: &str) -> bool {
        match self {
            Self::Pattern(pattern) => pattern.matches(value),
            Self::Choice(values) => values.ready.contains(value),
            Self::Integer { min, max } => {
                is_digits(value)
                    && value
                        .parse()
                        .is_ok_and(|number| (*min..=*max).contains(&number))
            }
            Self::Decimal => is_number(value),
        }
    }
}

/// Whether `text` is ASCII digits, with a fraction or without.
fn is_number(text: &str) -> bool {
    text.split_once('.').map_or_else(
        || is_digits(text),
        |(whole, fraction)| is_digits(whole) && is_digits(fraction),
    )
}

/// Whether `text` is one or more ASCII digits.
pub(crate) fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}
