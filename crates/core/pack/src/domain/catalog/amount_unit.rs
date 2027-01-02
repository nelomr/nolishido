// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use super::{InputKind, LanguageText};

/// A unit that the number of an amount can be in. It is only named: nothing says how many of it are in another.
#[derive(Debug)]
pub(crate) struct AmountUnit {
    /// The id of the kind of what is counted in this unit; nothing when it is for whatever is counted.
    pub(crate) of: Option<String>,
    pub(crate) name: LanguageText,
}

/// The unit, of `units`, of an amount of what is sent as `counted`: the first one for whatever is counted, or
/// whose kind, one of `kinds`, takes that text as it is, so a name that stands for a value is none. Nothing
/// when there is no such unit.
pub(crate) fn unit_of_counted<'u>(
    units: &'u [AmountUnit],
    kinds: &BTreeMap<String, InputKind>,
    counted: &str,
) -> Option<&'u AmountUnit> {
    units.iter().find(|unit| {
        unit.of
            .as_ref()
            .is_none_or(|id| kinds.get(id).is_some_and(|kind| kind.accepts(counted)))
    })
}
