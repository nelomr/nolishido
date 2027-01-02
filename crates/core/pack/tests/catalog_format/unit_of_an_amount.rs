// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirements "Unit of an amount" and "Units that are refused": the name of the unit that the number of an
//! amount is in, which the kind of what is counted can change. It is only said: nothing is converted.

use nolishido_pack::{QuestionType, parse_catalog};
use serde_json::{Value, json};

use crate::built_requests::take_only_query_inputs;
use crate::minimal_catalog::{Edit, declare_languages, minimal_catalog_with};
use crate::what_an_amount_counts::{add_kinds_of_sections_and_amounts, count};
use crate::{refusal, refused};

/// The units of the amount `copies`.
const UNITS: &str = "/types/0/inputs/1/units";

/// What is counted and is sent: a bundle, a box, and a section, which is neither.
const BUNDLE: &str = "B-12";
const BOX: &str = "X-7";
const SECTION: &str = "LAW";

/// Makes the minimal catalog one of schema 3 with the optional input `item`, which takes the code of a bundle,
/// of a box or of a section, and the amount `copies`, which counts it. The kind `bundle-id` gives the name
/// `Atlas` to a bundle.
fn count_bundles_boxes_and_sections(catalog: &mut Value) {
    catalog["catalog_schema"] = json!(3);
    add_kinds_of_sections_and_amounts(catalog);
    let kinds = &mut catalog["kinds"];
    kinds["bundle-id"] = json!({
        "is": "pattern", "pattern": "B-[0-9]+", "aliases": { "Atlas": BUNDLE },
        "hint": { "en": "A bundle" }
    });
    kinds["box-id"] = json!({ "is": "pattern", "pattern": "X-[0-9]+", "hint": { "en": "A box" } });
    kinds["item"] = json!({
        "is": "pattern", "pattern": "[BX]-[0-9]+|LAW|ART", "hint": { "en": "What to copy" }
    });
    take_only_query_inputs(catalog, &[("item", "item"), ("copies", "copies")]);
    count(catalog, 1, "item");
}

/// Each fault of a list of units, with the code of its refusal and its place from the list.
const FAULTS: [(&str, Edit, &str, &str); 11] = [
    (
        "a list with no entry",
        |catalog| give_units(catalog, &json!([])),
        "Catalog.Shape",
        "",
    ),
    (
        "an input that counts nothing",
        |catalog| {
            if let Value::Object(copies) = &mut catalog["types"][0]["inputs"][1] {
                copies.remove("counts");
            }
        },
        "Catalog.Shape",
        "",
    ),
    (
        "an entry for anything before another",
        |catalog| {
            give_units(
                catalog,
                &json!([
                    { "name": { "en": "sheets" } },
                    { "of": "bundle-id", "name": { "en": "bundles" } }
                ]),
            );
        },
        "Catalog.Shape",
        "/0",
    ),
    (
        "a kind that the catalog lacks",
        |catalog| {
            catalog["types"][0]["inputs"][1]["units"][0]["of"] = json!("nothing-like-it");
        },
        "Catalog.Reference",
        "/0/of",
    ),
    (
        "a kind that the catalog lacks, in the second entry",
        |catalog| {
            catalog["types"][0]["inputs"][1]["units"][1]["of"] = json!("nothing-like-it");
        },
        "Catalog.Reference",
        "/1/of",
    ),
    (
        "an empty name",
        |catalog| name_the_first_unit(catalog, ""),
        "Catalog.Text",
        "/0/name/en",
    ),
    (
        "a name with no letter",
        |catalog| name_the_first_unit(catalog, "100"),
        "Catalog.Text",
        "/0/name/en",
    ),
    (
        "a name with a hidden character",
        |catalog| name_the_first_unit(catalog, "bun\u{200D}dles"),
        "Catalog.Text",
        "/0/name/en",
    ),
    (
        "a name with a hidden character, in the second entry",
        |catalog| {
            catalog["types"][0]["inputs"][1]["units"][1]["name"]["en"] = json!("she\u{200D}ets");
        },
        "Catalog.Text",
        "/1/name/en",
    ),
    (
        "a name of 41 characters",
        |catalog| name_the_first_unit(catalog, &"a".repeat(41)),
        "Catalog.Text",
        "/0/name/en",
    ),
    (
        "a name with no French",
        |catalog| {
            declare_languages(catalog, &["en", "fr"]);
            catalog["types"][0]["inputs"][1]["units"][0]["name"] = json!({ "en": "bundles" });
        },
        "Catalog.Language",
        "/0/name",
    ),
];

/// Names with a letter that do not begin with one, or that end with a space: beside `1`, the first reads as
/// `1 000 sheets`. U+216B is the Roman numeral twelve, which is alphabetic and a number.
const NAMES_THAT_BLUR_THE_NUMBER: [&str; 8] = [
    "000 sheets",
    ",000 sheets",
    ".5 sheets",
    "²x",
    "\u{216B} sheets",
    " sheets",
    "sheets ",
    "\u{301}sheets",
];

/// Names that begin with a letter, of any script and with or without a case.
const NAMES_BESIDE_A_NUMBER: [&str; 5] = ["sheets", "loose sheets", "µm", "Blätter", "冊"];

/// The catalog with the amount `copies`, in the units `units`.
fn catalog_with_units(units: &Value) -> Result<String, serde_json::Error> {
    minimal_catalog_with(|catalog| {
        count_bundles_boxes_and_sections(catalog);
        give_units(catalog, units);
    })
}

/// Gives the amount `copies` the units `units`.
fn give_units(catalog: &mut Value, units: &Value) {
    catalog["types"][0]["inputs"][1]["units"] = units.clone();
}

/// The unit of `copies` in `catalog` for each text of `counted`, or the refusal of `catalog`.
fn units_for<const COUNT: usize>(
    catalog: &str,
    counted: [&str; COUNT],
) -> Result<[Option<String>; COUNT], (String, String)> {
    let catalog =
        parse_catalog(catalog.as_bytes()).map_err(|error| (error.code().to_owned(), error.at()))?;
    Ok(counted.map(|counted| {
        catalog
            .question_types()
            .flat_map(QuestionType::inputs)
            .filter(|input| input.name() == "copies")
            .find_map(|copies| catalog.unit(copies, counted, "en"))
            .map(str::to_owned)
    }))
}

/// The units that a scenario expects, in the order of what is counted.
fn units<const COUNT: usize>(names: [Option<&str>; COUNT]) -> [Option<String>; COUNT] {
    names.map(|name| name.map(str::to_owned))
}

/// Names the first unit of `copies` `name`.
fn name_the_first_unit(catalog: &mut Value, name: &str) {
    catalog["types"][0]["inputs"][1]["units"][0]["name"]["en"] = json!(name);
}

/// The refusal of the catalog whose copies are in bundles, or in sheets for the rest, changed by `edit`.
fn refusal_with(
    edit: impl FnOnce(&mut Value),
) -> Result<Option<(String, String)>, serde_json::Error> {
    let catalog = minimal_catalog_with(|catalog| {
        count_bundles_boxes_and_sections(catalog);
        give_units(
            catalog,
            &json!([
                { "of": "bundle-id", "name": { "en": "bundles" } },
                { "name": { "en": "sheets" } }
            ]),
        );
        edit(catalog);
    })?;
    Ok(refusal(&catalog))
}

#[test]
fn unit_that_depends_on_what_is_counted() {
    let catalog = catalog_with_units(&json!([
        { "of": "bundle-id", "name": { "en": "bundles" } },
        { "of": "box-id", "name": { "en": "boxes" } }
    ]))
    .expect("the minimal catalog is JSON");

    assert_eq!(
        units_for(&catalog, [BUNDLE, BOX, SECTION]),
        Ok(units([Some("bundles"), Some("boxes"), None]))
    );
}

#[test]
fn unit_whatever_is_counted() {
    let catalog = catalog_with_units(&json!([
        { "of": "bundle-id", "name": { "en": "bundles" } },
        { "name": { "en": "sheets" } }
    ]))
    .expect("the minimal catalog is JSON");

    assert_eq!(
        units_for(&catalog, [BUNDLE, SECTION]),
        Ok(units([Some("bundles"), Some("sheets")]))
    );
}

#[test]
fn value_that_two_entries_take() {
    // `section` and `item` both take `LAW`. Neither the ids of the kinds nor the names are in alphabetical
    // order.
    let catalog = catalog_with_units(&json!([
        { "of": "section", "name": { "en": "volumes" } },
        { "of": "item", "name": { "en": "booklets" } }
    ]))
    .expect("the minimal catalog is JSON");

    assert_eq!(
        units_for(&catalog, [SECTION]),
        Ok(units([Some("volumes")])),
        "the unit of LAW"
    );
}

#[test]
fn name_of_an_item_is_looked_at_by_what_it_sends() {
    let catalog = minimal_catalog_with(|catalog| {
        count_bundles_boxes_and_sections(catalog);
        catalog["types"][0]["inputs"][0]["kind"] = json!("bundle-id");
        give_units(
            catalog,
            &json!([{ "of": "bundle-id", "name": { "en": "bundles" } }]),
        );
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        units_for(&catalog, [BUNDLE, "Atlas"]),
        Ok(units([Some("bundles"), None])),
        "what Atlas sends, and Atlas"
    );
}

#[test]
fn each_fault_of_a_list_of_units() {
    for (case, edit, code, place) in FAULTS {
        let found = refusal_with(edit).expect("the minimal catalog is JSON");

        assert_eq!(
            found,
            Some(refused(code, &format!("{UNITS}{place}"))),
            "{case}"
        );
    }
    for name in NAMES_THAT_BLUR_THE_NUMBER {
        let found = refusal_with(|catalog| name_the_first_unit(catalog, name))
            .expect("the minimal catalog is JSON");

        assert_eq!(
            found,
            Some(refused("Catalog.Text", &format!("{UNITS}/0/name/en"))),
            "the name {name:?}"
        );
    }
    for name in NAMES_BESIDE_A_NUMBER {
        let found = refusal_with(|catalog| name_the_first_unit(catalog, name))
            .expect("the minimal catalog is JSON");

        assert_eq!(found, None, "the name {name:?}");
    }
    // `é` takes two bytes, so a length in bytes gives another verdict.
    let longest_name = refusal_with(|catalog| name_the_first_unit(catalog, &"é".repeat(40)))
        .expect("the minimal catalog is JSON");
    assert_eq!(longest_name, None, "a name of 40 characters");
}

#[test]
fn more_entries_than_a_list_holds() {
    let entry = json!({ "of": "bundle-id", "name": { "en": "bundles" } });
    for (entries, expected) in [
        (1_000, None),
        (1_001, Some(refused("Catalog.Limit", UNITS))),
    ] {
        let catalog =
            catalog_with_units(&json!(vec![&entry; entries])).expect("the minimal catalog is JSON");

        assert_eq!(refusal(&catalog), expected, "a list of {entries} entries");
    }
}

#[test]
fn unit_does_not_say_how_many_of_another_it_is() {
    let catalog = catalog_with_units(&json!([{ "name": { "en": "bundles" } }]))
        .expect("the minimal catalog is JSON")
        .replace(
            r#"[{"name":{"en":"bundles"}}]"#,
            "[{\n\"sheets\": 500,\"name\":{\"en\":\"bundles\"}}]",
        );

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Shape", "line 2, column 8"))
    );
}
