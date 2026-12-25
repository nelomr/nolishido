// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Whether a JSON text holds too many values, found by reading it without building any of them.

use std::fmt;

use serde::Deserializer;
use serde::de::{DeserializeSeed, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};

use super::number_object::{NextName, number_of};

/// Whether `text` holds more than `most` JSON values: the whole one and every object, list, text, number,
/// boolean and `null` inside it, at any depth. Names are not counted; the values of a repeated name are,
/// each time. The reading stops at the first value over `most`.
///
/// # Errors
///
/// The error of `serde_json` when the text is not JSON up to where the reading stops.
pub(super) fn holds_more_values(text: &[u8], most: usize) -> serde_json::Result<bool> {
    runs_over(
        text,
        ValueCounter {
            left: Some(most),
            members: None,
        },
    )
}

/// As [`holds_more_values`], for the value of the member `name` of the object `text` alone: that object,
/// its names and its other members are read and not counted.
pub(super) fn member_holds_more_values(
    text: &[u8],
    name: &'static str,
    most: usize,
) -> serde_json::Result<bool> {
    runs_over(
        text,
        ValueCounter {
            left: Some(most),
            members: Some(Members::Only(name)),
        },
    )
}

/// As [`holds_more_values`], without the value of the member `name` of the object `text`: that value is
/// skipped without decoding it.
pub(super) fn other_members_hold_more_values(
    text: &[u8],
    name: &'static str,
    most: usize,
) -> serde_json::Result<bool> {
    runs_over(
        text,
        ValueCounter {
            left: Some(most),
            members: Some(Members::AllBut(name)),
        },
    )
}

/// Whether `counter` finds one value too many in `text`.
fn runs_over(text: &[u8], mut counter: ValueCounter) -> serde_json::Result<bool> {
    let mut deserializer = serde_json::Deserializer::from_slice(text);
    let read = counter
        .deserialize(&mut deserializer)
        .and_then(|()| deserializer.end());
    if counter.left.is_none() {
        return Ok(true);
    }
    read.map(|()| false)
}

/// The members of an object that are counted.
enum Members {
    /// The one of this name; the object is not counted.
    Only(&'static str),
    /// Every one but those of this name; the object is one more value.
    AllBut(&'static str),
}

impl Members {
    /// Whether the values of the member `name` are counted.
    fn include(&self, name: &str) -> bool {
        match self {
            Self::Only(only) => name == *only,
            Self::AllBut(other) => name != *other,
        }
    }
}

struct ValueCounter {
    /// How many more values the text may hold; nothing once it holds one too many.
    left: Option<usize>,
    /// The members of the outermost object to count; taken when that object is reached, so that no
    /// object inside it is filtered.
    members: Option<Members>,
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

    /// Counts the values of the `members` of `object` and skips the other members.
    fn count_members<'de, A: MapAccess<'de>>(
        &mut self,
        members: &Members,
        mut object: A,
    ) -> Result<(), A::Error> {
        if let Members::AllBut(_) = members {
            self.count_one()?;
        }
        while let Some(name) = object.next_key::<String>()? {
            if members.include(&name) {
                object.next_value_seed(&mut *self)?;
            } else {
                object.next_value::<IgnoredAny>()?;
            }
        }
        Ok(())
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

    #[mutants::skip] // only writes the text of serde's error, which every caller discards; Visitor::expecting is required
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
        if let Some(members) = self.members.take() {
            return self.count_members(&members, object);
        }
        let mut name = object.next_key::<NextName<IgnoredAny>>();
        if let Ok(Some(NextName::OfNumber)) = name {
            return number_of(object, self);
        }
        // The object counts before a fault in its first name.
        self.count_one()?;
        while name?.is_some() {
            object.next_value_seed(&mut *self)?;
            name = object.next_key();
        }
        Ok(())
    }
}
