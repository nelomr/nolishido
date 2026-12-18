// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A wire value that only a JSON object can give.
//!
//! serde derive also accepts a struct given as a JSON array (its generated `visit_seq`), where
//! `deny_unknown_fields` does not act. Wrapping a derived DTO in [`JsonObject`] asks the format for a
//! map only (`Deserializer::deserialize_map`) and hands the map to the DTO's own `Deserialize`
//! through `MapAccessDeserializer`, so unknown and duplicate members stay refused.

use std::fmt;
use std::marker::PhantomData;

use serde::de::value::MapAccessDeserializer;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// A `T` deserialized from a JSON object only; any other JSON value is refused.
pub(super) struct JsonObject<T>(pub(super) T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for JsonObject<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer
            .deserialize_map(JsonObjectVisitor(PhantomData))
            .map(JsonObject)
    }
}

struct JsonObjectVisitor<T>(PhantomData<T>);

impl<'de, T: Deserialize<'de>> Visitor<'de> for JsonObjectVisitor<T> {
    type Value = T;

    #[mutants::skip] // only writes the text of serde's error, which every caller discards via map_err(|_| ...); Visitor::expecting is required
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
        T::deserialize(MapAccessDeserializer::new(map))
    }
}
