// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A JSON map that holds every name once.
//!
//! A `serde_json` map keeps the last value of a repeated name. [`UniqueNameMap`] asks the format for
//! a map only (`Deserializer::deserialize_map`) and refuses a name already read, as I-JSON requires
//! (RFC 7493 section 2.3: object names MUST be unique).

use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;

use serde::de::{Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// A map from name to `V`, deserialized from a JSON object whose names are unique; any other JSON
/// value, or a repeated name, is refused.
pub(super) struct UniqueNameMap<V>(BTreeMap<String, V>);

impl<V> UniqueNameMap<V> {
    /// The names and their values, in name order.
    pub(super) fn into_entries(self) -> impl Iterator<Item = (String, V)> {
        self.0.into_iter()
    }

    /// The names and their values, as a map.
    pub(super) fn into_map(self) -> BTreeMap<String, V> {
        self.0
    }

    /// The values, in name order.
    pub(super) fn into_values(self) -> impl Iterator<Item = V> {
        self.0.into_values()
    }
}

impl<'de, V: Deserialize<'de>> Deserialize<'de> for UniqueNameMap<V> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(UniqueNameMapVisitor(PhantomData))
    }
}

struct UniqueNameMapVisitor<V>(PhantomData<V>);

impl<'de, V: Deserialize<'de>> Visitor<'de> for UniqueNameMapVisitor<V> {
    type Value = UniqueNameMap<V>;

    #[mutants::skip] // only writes the text of serde's error, which every caller discards via map_err(|_| ...); Visitor::expecting is required
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON object whose names are unique")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut entries = BTreeMap::new();
        while let Some((name, value)) = map.next_entry::<String, V>()? {
            if entries.insert(name, value).is_some() {
                return Err(A::Error::custom("a name is repeated in a JSON object"));
            }
        }
        Ok(UniqueNameMap(entries))
    }
}
