// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Which members each `catalog_schema` has, of those that schema 1 does not: a table by the object that
//! takes them.

/// The members that only some schemas have, by the object that takes them.
pub(super) struct LaterMembers {
    pub(super) kind: &'static [&'static str],
    pub(super) question_type: &'static [&'static str],
    pub(super) input: &'static [&'static str],
    /// Those of a value of a block; a value inside a group takes none.
    pub(super) block_value: &'static [&'static str],
}

/// Schema 1, which has none of them.
const NO_LATER_MEMBERS: LaterMembers = LaterMembers {
    kind: &[],
    question_type: &[],
    input: &[],
    block_value: &[],
};

/// Those of schema 2: the members that say how to read a question and the texts that say more to people.
const MEMBERS_OF_SCHEMA_2: LaterMembers = LaterMembers {
    kind: &[],
    question_type: &["by_order"],
    input: &[
        "marks",
        "only_marked",
        "not_beside",
        "when_left_out",
        "counts",
    ],
    block_value: &["label"],
};

/// Those of schema 3: all of schema 2, the help of a value and the units of an amount.
const MEMBERS_OF_SCHEMA_3: LaterMembers = LaterMembers {
    kind: &["help"],
    input: &[
        "marks",
        "only_marked",
        "not_beside",
        "when_left_out",
        "counts",
        "help",
        "units",
    ],
    ..MEMBERS_OF_SCHEMA_2
};

/// The members that a catalog of `catalog_schema`, a known one, has.
pub(super) fn later_members(catalog_schema: u64) -> &'static LaterMembers {
    match catalog_schema {
        0 | 1 => &NO_LATER_MEMBERS,
        2 => &MEMBERS_OF_SCHEMA_2,
        _ => &MEMBERS_OF_SCHEMA_3,
    }
}
