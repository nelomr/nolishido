// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Members of schema 3 in an earlier schema": the help of a kind, that of an input and the units
//! of an amount are refused in schemas 1 and 2, before what they hold is looked at, and are read from a
//! catalog of schema 3 as they were written. Their texts are no words.

use nolishido_pack::{Catalog, QuestionType, TypeInput, parse_catalog};
use serde_json::{Value, json};

use crate::bounded_words::{PLACES_IN_SCHEMA_2, hold_words};
use crate::built_requests::take_only_query_inputs;
use crate::minimal_catalog::{
    Edit, MINIMAL_CATALOG, append_query_input, declare_languages, minimal_catalog_with,
};
use crate::what_an_amount_counts::{add_kinds_of_sections_and_amounts, count};
use crate::{refusal, refused};

/// The places of the three members in `catalog_of_schema`.
const HELP_OF_A_KIND: &str = "/kinds/section/help";
const HELP_OF_AN_INPUT: &str = "/types/0/inputs/1/help";
const UNITS: &str = "/types/0/inputs/1/units";

/// The minimal catalog in `schema` and in English and French, changed by `edit`. Its optional inputs are `item`,
/// of the kind `section`, and `copies`, an amount that counts it but in schema 1, which has no `counts`.
fn catalog_of_schema(schema: u64, edit: Edit) -> Result<String, serde_json::Error> {
    minimal_catalog_with(|catalog| {
        catalog["catalog_schema"] = json!(schema);
        add_kinds_of_sections_and_amounts(catalog);
        catalog["kinds"]["law"] =
            json!({ "is": "choice", "values": ["LAW"], "hint": { "en": "Law books" } });
        take_only_query_inputs(catalog, &[("item", "section"), ("copies", "copies")]);
        if schema > 1 {
            count(catalog, 1, "item");
        }
        declare_languages(catalog, &["en", "fr"]);
        edit(catalog);
    })
}

/// The help of each input of `catalog`, and its unit when `LAW` and when `ART` is counted, each in English and
/// in French; or the refusal of `catalog`.
fn read_members(catalog: &str) -> Result<Value, (String, String)> {
    parse_catalog(catalog.as_bytes())
        .map(|catalog| {
            catalog
                .question_types()
                .flat_map(QuestionType::inputs)
                .map(|input| read_members_of(&catalog, input))
                .collect()
        })
        .map_err(|error| (error.code().to_owned(), error.at()))
}

fn read_members_of(catalog: &Catalog, input: &TypeInput) -> Value {
    let help = ["en", "fr"].map(|language| catalog.help(input, language));
    let units = ["LAW", "ART"]
        .map(|counted| ["en", "fr"].map(|language| catalog.unit(input, counted, language)));
    json!({ "help": help, "units": units })
}

#[test]
fn each_member_in_each_schema() {
    let none = json!([null, null]);
    let no_units = json!([none, none]);
    let cases: [(&str, Edit, &str, Value); 3] = [
        (
            "help of a kind",
            |catalog| {
                catalog["kinds"]["section"]["help"] =
                    json!({ "en": "The word on the shelf.", "fr": "Le mot du rayon." });
            },
            HELP_OF_A_KIND,
            json!([
                { "help": ["The word on the shelf.", "Le mot du rayon."], "units": no_units },
                { "help": none, "units": no_units }
            ]),
        ),
        (
            "help of an input",
            |catalog| {
                catalog["types"][0]["inputs"][1]["help"] =
                    json!({ "en": "A whole number.", "fr": "Un nombre entier." });
            },
            HELP_OF_AN_INPUT,
            json!([
                { "help": none, "units": no_units },
                { "help": ["A whole number.", "Un nombre entier."], "units": no_units }
            ]),
        ),
        (
            "units",
            |catalog| {
                catalog["types"][0]["inputs"][1]["units"] = json!([
                    { "of": "law", "name": { "en": "volumes", "fr": "tomes" } },
                    { "name": { "en": "sheets", "fr": "feuilles" } }
                ]);
            },
            UNITS,
            json!([
                { "help": none, "units": no_units },
                { "help": none, "units": [["volumes", "tomes"], ["sheets", "feuilles"]] }
            ]),
        ),
    ];

    for (case, edit, place, written) in cases {
        for (schema, expected) in [
            (1, Err(refused("Catalog.Shape", place))),
            (2, Err(refused("Catalog.Shape", place))),
            (3, Ok(written)),
        ] {
            let catalog = catalog_of_schema(schema, edit).expect("the minimal catalog is JSON");

            assert_eq!(
                read_members(&catalog),
                expected,
                "{case} in schema {schema}"
            );
        }
    }
}

#[test]
fn what_a_member_holds_is_not_looked_at_in_an_earlier_schema() {
    let cases: [(&str, Edit, &str); 3] = [
        (
            "an empty help of a kind, with no French",
            |catalog| catalog["kinds"]["section"]["help"] = json!({ "en": "" }),
            HELP_OF_A_KIND,
        ),
        (
            "an empty help of an input, with no French",
            |catalog| catalog["types"][0]["inputs"][1]["help"] = json!({ "en": "" }),
            HELP_OF_AN_INPUT,
        ),
        (
            "units whose first entry is for anything",
            |catalog| {
                let unit = json!({ "name": { "en": "sheets", "fr": "feuilles" } });
                catalog["types"][0]["inputs"][1]["units"] = json!([unit, unit]);
            },
            UNITS,
        ),
    ];

    for (case, edit, place) in cases {
        for schema in [1, 2] {
            let catalog = catalog_of_schema(schema, edit).expect("the minimal catalog is JSON");

            assert_eq!(
                refusal(&catalog),
                Some(refused("Catalog.Shape", place)),
                "{case}, in schema {schema}"
            );
        }
    }
}

#[test]
fn member_of_schema_3_given_as_null_is_refused() {
    let schema_3 = MINIMAL_CATALOG.replace(r#""catalog_schema": 1"#, r#""catalog_schema": 3"#);
    let (of_a_kind, of_an_input) = (r#""is": "choice","#, r#""kind": "branch","#);
    for (case, before, member, place) in [
        (
            "the help of a kind",
            of_a_kind,
            r#""help": null"#,
            "line 14, column 12",
        ),
        (
            "the help of an input",
            of_an_input,
            r#""help": null"#,
            "line 41, column 12",
        ),
        (
            "units",
            of_an_input,
            r#""units": null"#,
            "line 41, column 13",
        ),
        (
            "the kind of a unit",
            of_an_input,
            "\"units\": [{ \"name\": { \"en\": \"sheets\" },\n\"of\": null }]",
            "line 42, column 10",
        ),
    ] {
        let catalog = schema_3.replace(before, &format!("{before}\n{member},"));

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
}

#[test]
fn texts_of_schema_3_are_no_words() {
    let catalog = minimal_catalog_with(|catalog| {
        hold_words(catalog, 2, &PLACES_IN_SCHEMA_2, None);
        catalog["catalog_schema"] = json!(3);
        add_kinds_of_sections_and_amounts(catalog);
        append_query_input(catalog, "item", "section");
        append_query_input(catalog, "copies", "copies");
        count(catalog, 2, "item");
        catalog["kinds"]["section"]["help"] = json!({ "en": "The word on the shelf." });
        let copies = &mut catalog["types"][0]["inputs"][2];
        copies["help"] = json!({ "en": "A whole number." });
        copies["units"] = json!([{ "name": { "en": "sheets" } }]);
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}
