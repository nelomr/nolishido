// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Whether a JSON text holds too many values, found by reading it without building any of them.

use std::fmt;

use serde::Deserializer;
use serde::de::{DeserializeSeed, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};

/// Whether `text` holds more than `most` JSON values: the whole one and every object, list, text, number,
/// boolean and `null` inside it, at any depth. Names are not counted; the values of a repeated name are,
/// each time. The reading stops at the first value over `most`.
///
/// # Errors
///
/// The error of `serde_json` when the text is not JSON up to where the reading stops.
pub(super) fn holds_more_values(text: &[u8], most: usize) -> serde_json::Result<bool> {
    let mut counter = ValueCounter { left: Some(most) };
    let mut deserializer = serde_json::Deserializer::from_slice(text);
    let read = counter
        .deserialize(&mut deserializer)
        .and_then(|()| deserializer.end());
    if counter.left.is_none() {
        return Ok(true);
    }
    read.map(|()| false)
}

struct ValueCounter {
    /// How many more values the text may hold; nothing once it holds one too many.
    left: Option<usize>,
}

impl ValueCounter {
    /// Counts one more value; the error only stops the reading.
    fn count_one<E: Error>(&mut self) -> Result<(), E> {
        self.left = self.left.and_then(|left| left.checked_sub(1));
        match self.left {
            Some(_) => Ok(()),
            None => Err(E::custom("too many values")),
        }
    }
}

impl<'de> DeserializeSeed<'de> for &mut ValueCounter {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for &mut ValueCounter {
    type Value = ();

    #[mutants::skip] // only writes the text of serde's error, which every caller discards via unreadable(...); Visitor::expecting is required
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_unit<E: Error>(self) -> Result<(), E> {
        self.count_one()
    }

    fn visit_bool<E: Error>(self, _value: bool) -> Result<(), E> {
        self.count_one()
    }

    fn visit_u64<E: Error>(self, _value: u64) -> Result<(), E> {
        self.count_one()
    }

    fn visit_i64<E: Error>(self, _value: i64) -> Result<(), E> {
        self.count_one()
    }

    fn visit_f64<E: Error>(self, _value: f64) -> Result<(), E> {
        self.count_one()
    }

    fn visit_str<E: Error>(self, _value: &str) -> Result<(), E> {
        self.count_one()
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<(), A::Error> {
        self.count_one()?;
        while list.next_element_seed(&mut *self)?.is_some() {}
        Ok(())
    }

    fn visit_map<A: MapAccess<'de>>(self, mut object: A) -> Result<(), A::Error> {
        self.count_one()?;
        while object.next_key::<IgnoredAny>()?.is_some() {
            object.next_value_seed(&mut *self)?;
        }
        Ok(())
    }
}
