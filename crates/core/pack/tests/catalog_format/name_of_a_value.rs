// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Name that stands for a value": the first alias of the kind of an input, in alphabetical
//! order of the bytes, whose target is the text the input would send and which is not that text.

use std::error::Error;

use nolishido_pack::{QuestionType, parse_catalog};
use serde_json::{Value, json};

use crate::minimal_catalog::{append_query_input, minimal_catalog_with};

/// The names that stand for each of `texts`, given for the input `index` of the minimal catalog changed by
/// `edit`.
fn names_of<const COUNT: usize>(
    edit: fn(&mut Value),
    index: usize,
    texts: [&str; COUNT],
) -> Result<[Option<String>; COUNT], Box<dyn Error>> {
    let written = minimal_catalog_with(edit)?;
    let catalog = parse_catalog(written.as_bytes())?;
    let input = catalog
        .question_types()
        .flat_map(QuestionType::inputs)
        .nth(index)
        .ok_or("the catalog has no such input")?;
    Ok(texts.map(|text| catalog.name_of(input, text).map(str::to_owned)))
}

fn give_the_branches_aliases(catalog: &mut Value) {
    catalog["kinds"]["branch"]["values"] = json!(["central", "north", "east", "south"]);
    catalog["kinds"]["branch"]["aliases"] = json!({
        "Main Desk": "central",
        "Central Library": "central",
        "North": "north",
        "east": "east"
    });
}

/// Aliases whose order by bytes is not the order without case, a value whose first alias is itself, and
/// another kind with an alias of the same target.
fn give_aliases_that_tell_the_order_apart(catalog: &mut Value) {
    catalog["kinds"]["branch"]["values"] = json!(["central", "west"]);
    catalog["kinds"]["branch"]["aliases"] = json!({
        "atrium": "central",
        "Zone": "central",
        "west": "west",
        "wing": "west"
    });
    catalog["kinds"]["desk"] = json!({
        "is": "choice",
        "values": ["central"],
        "aliases": { "Annex": "central" },
        "hint": { "en": "A desk" }
    });
    append_query_input(catalog, "desk", "desk");
}

#[test]
fn name_of_a_value() {
    let of_the_branches = names_of(
        give_the_branches_aliases,
        0,
        ["central", "north", "east", "south"],
    )
    .expect("the catalog is accepted");
    let in_byte_order = names_of(
        give_aliases_that_tell_the_order_apart,
        0,
        ["central", "west"],
    )
    .expect("the catalog is accepted");
    let of_the_desk = names_of(give_aliases_that_tell_the_order_apart, 1, ["central"])
        .expect("the catalog is accepted");

    let name = |name: &str| Some(name.to_owned());
    assert_eq!(
        (of_the_branches, in_byte_order, of_the_desk),
        (
            [name("Central Library"), name("North"), None, None],
            [name("Zone"), name("wing")],
            [name("Annex")],
        )
    );
}
