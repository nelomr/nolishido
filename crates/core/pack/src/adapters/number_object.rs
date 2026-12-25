// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Telling an object from a number that `serde_json` gives as one.
//!
//! When any crate of the build turns on its feature `arbitrary_precision`, `serde_json` gives a visitor each
//! number that is not an integer of 64 bits as an object: one name of its own, and the text of the number. What
//! is read here is the same in every build.

use std::fmt;
use std::marker::PhantomData;

use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// What the next name of an object is.
pub(super) enum NextName<N> {
    /// The name of a member, received in the text.
    Member(N),
    /// The name that `serde_json` gives a number; [`number_of`] reads it.
    OfNumber,
}

impl<'de, N: Deserialize<'de>> Deserialize<'de> for NextName<N> {
    /// Asks for an optional name. A name of the text cannot be `null`, so it is given as one that is there,
    /// whatever it says; the name that `serde_json` makes up is given as its text, whatever is asked for.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_option(NextNameVisitor(PhantomData))
    }
}

struct NextNameVisitor<N>(PhantomData<N>);

impl<'de, N: Deserialize<'de>> Visitor<'de> for NextNameVisitor<N> {
    type Value = NextName<N>;

    #[mutants::skip] // only writes the text of serde's error, which every caller discards; Visitor::expecting is required
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the name of a member")
    }

    fn visit_some<D: Deserializer<'de>>(self, name: D) -> Result<NextName<N>, D::Error> {
        N::deserialize(name).map(NextName::Member)
    }

    fn visit_str<E: Error>(self, _name: &str) -> Result<NextName<N>, E> {
        Ok(NextName::OfNumber)
    }
}

/// Gives `visitor` the number whose name was just read from `object`, as `serde_json` gives it without that
/// feature: an integer of 64 bits, or a double.
///
/// # Errors
///
/// A number too large for a double, which `serde_json` refuses without that feature.
pub(super) fn number_of<'de, A: MapAccess<'de>, T>(
    mut object: A,
    visitor: impl for<'n> Visitor<'n, Value = T>,
) -> Result<T, A::Error> {
    let text = object.next_value::<String>()?;
    // Asked for a double, `serde_json` gives any number in the same way with and without that feature.
    serde_json::Deserializer::from_slice(text.as_bytes())
        .deserialize_f64(visitor)
        // The place in `error` is that inside the number: without one, `serde_json` puts that of the text.
        .map_err(|_| A::Error::custom("the number is refused"))
}
