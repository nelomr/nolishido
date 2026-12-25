// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One JSON object in which no object, at any depth, repeats a name, and no number is out of range.
//!
//! `serde_json` keeps the last value of a repeated name, and another reader may keep the first: one would sign what
//! the other did not show. So the whole text is read once before any member is taken from it.

use std::collections::BTreeSet;
use std::fmt;

use serde::de::{Error as _, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::domain::X402Error;

#[cfg(test)]
mod tests;

/// The text of `bytes`, once it is proved to have nothing that [`X402Error::NotPlainJson`] names.
pub(super) fn plain_object(bytes: &[u8]) -> Result<&str, X402Error> {
    let text = str::from_utf8(bytes).map_err(|_| X402Error::NotPlainJson)?;
    let mut json = serde_json::Deserializer::from_str(text);
    json.deserialize_map(PlainValueVisitor)
        .and_then(|PlainValue| json.end())
        .map_err(|_| X402Error::NotPlainJson)?;
    if numbers_are_in_range(text) {
        Ok(text)
    } else {
        Err(X402Error::NotPlainJson)
    }
}

/// Whether each number of `text`, which is one JSON value, fits in an `f64`. What is inside a string is no number.
///
/// It is ours because `serde_json` stops refusing such a number when any crate of the build turns on its feature
/// `arbitrary_precision`.
fn numbers_are_in_range(text: &str) -> bool {
    let mut is_in_string = false;
    let mut is_escaped = false;
    // Every character is a cut but those of a number outside a string. What is left between two cuts is a number,
    // or nothing, or the `e` of `true` and `false`, which do not parse.
    let mut pieces = text.split(|character| {
        if is_escaped {
            is_escaped = false;
        } else if character == '\\' {
            is_escaped = true;
        } else if character == '"' {
            is_in_string = !is_in_string;
        }
        is_in_string || !matches!(character, '0'..='9' | '+' | '-' | '.' | 'e' | 'E')
    });
    !pieces.any(|piece| piece.parse().is_ok_and(f64::is_infinite))
}

/// A JSON value that was read whole and not kept.
struct PlainValue;

impl<'de> Deserialize<'de> for PlainValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(PlainValueVisitor)
    }
}

/// Reads any JSON value, and keeps only the names of the objects that are open.
struct PlainValueVisitor;

impl<'de> Visitor<'de> for PlainValueVisitor {
    type Value = PlainValue;

    #[mutants::skip] // only writes the text of serde's error, which every caller discards via map_err(|_| ...); Visitor::expecting is required
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("JSON whose objects have unique names")
    }

    fn visit_unit<E>(self) -> Result<PlainValue, E> {
        Ok(PlainValue)
    }

    fn visit_bool<E>(self, _: bool) -> Result<PlainValue, E> {
        Ok(PlainValue)
    }

    fn visit_i64<E>(self, _: i64) -> Result<PlainValue, E> {
        Ok(PlainValue)
    }

    fn visit_u64<E>(self, _: u64) -> Result<PlainValue, E> {
        Ok(PlainValue)
    }

    fn visit_f64<E>(self, _: f64) -> Result<PlainValue, E> {
        Ok(PlainValue)
    }

    fn visit_str<E>(self, _: &str) -> Result<PlainValue, E> {
        Ok(PlainValue)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<PlainValue, A::Error> {
        while let Some(PlainValue) = list.next_element()? {}
        Ok(PlainValue)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut object: A) -> Result<PlainValue, A::Error> {
        let mut names = BTreeSet::new();
        while let Some((name, PlainValue)) = object.next_entry::<String, PlainValue>()? {
            if !names.insert(name) {
                return Err(A::Error::custom("a name is repeated in a JSON object"));
            }
        }
        Ok(PlainValue)
    }
}
