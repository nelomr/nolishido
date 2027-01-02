// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Help of a value": a text, apart from the hint, for who asks to read more about a value. It is
//! that of the input, else that of its kind, and nothing is made in its place when neither has one.

use nolishido_pack::{Catalog, QuestionType, TypeInput, parse_catalog};
use serde_json::{Value, json};

use crate::built_requests::take_only_query_inputs;
use crate::minimal_catalog::{declare_languages, minimal_catalog_with};
use crate::{refusal, refused};

/// The help of the kind `isbn`.
const HELP_OF_THE_KIND: &str = "The number over the bar code.";

/// The help of the input `copy`.
const HELP_OF_THE_COPY: &str = "The number on the label inside the cover.";

/// Makes the minimal catalog one of schema 3 with the optional inputs `book` and `copy` of the kind `isbn`, and
/// `shelf` of the kind `branch`. `isbn` and `copy` have a help.
fn help_with_books_and_copies(catalog: &mut Value) {
    catalog["catalog_schema"] = json!(3);
    catalog["kinds"]["isbn"] = json!({
        "is": "pattern", "pattern": "[0-9]{10}", "hint": { "en": "Enter an ISBN." },
        "help": { "en": HELP_OF_THE_KIND }
    });
    take_only_query_inputs(
        catalog,
        &[("book", "isbn"), ("copy", "isbn"), ("shelf", "branch")],
    );
    catalog["types"][0]["inputs"][1]["help"] = json!({ "en": HELP_OF_THE_COPY });
}

/// Adds the kinds `floor`, an integer, and `length`, a decimal; with `branch` and `isbn` there is one of each
/// form.
fn add_kinds_of_numbers(catalog: &mut Value) {
    catalog["kinds"]["floor"] =
        json!({ "is": "integer", "min": 0, "max": 9, "hint": { "en": "A floor" } });
    catalog["kinds"]["length"] = json!({ "is": "decimal", "hint": { "en": "A length" } });
}

/// What `read` gives for each input of `catalog`, or the refusal of `catalog`.
fn read_each_input(
    catalog: &str,
    read: fn(&Catalog, &TypeInput) -> Value,
) -> Result<Value, (String, String)> {
    parse_catalog(catalog.as_bytes())
        .map(|catalog| {
            catalog
                .question_types()
                .flat_map(QuestionType::inputs)
                .map(|input| read(&catalog, input))
                .collect()
        })
        .map_err(|error| (error.code().to_owned(), error.at()))
}

/// The refusal of the catalog with books and copies, changed by `edit`.
fn refusal_with(
    edit: impl FnOnce(&mut Value),
) -> Result<Option<(String, String)>, serde_json::Error> {
    let catalog = minimal_catalog_with(|catalog| {
        help_with_books_and_copies(catalog);
        edit(catalog);
    })?;
    Ok(refusal(&catalog))
}

/// Puts `help` at `place`, where the catalog with books and copies has one.
fn put_help(catalog: &mut Value, place: &str, help: Value) {
    if let Some(written) = catalog.pointer_mut(place) {
        *written = help;
    }
}

#[test]
fn help_of_the_input_before_that_of_its_kind() {
    let catalog =
        minimal_catalog_with(help_with_books_and_copies).expect("the minimal catalog is JSON");

    let read = read_each_input(&catalog, |catalog, input| {
        json!({
            "name": input.name(),
            "help": catalog.help(input, "en"),
            "hint": catalog.hint(input, "en"),
        })
    });

    assert_eq!(
        read,
        Ok(json!([
            { "name": "book", "help": HELP_OF_THE_KIND, "hint": "Enter an ISBN." },
            { "name": "copy", "help": HELP_OF_THE_COPY, "hint": "Enter an ISBN." },
            { "name": "shelf", "help": null, "hint": "The name of a branch" }
        ]))
    );
}

#[test]
fn help_in_two_languages() {
    let catalog = minimal_catalog_with(|catalog| {
        help_with_books_and_copies(catalog);
        declare_languages(catalog, &["en", "fr"]);
        catalog["kinds"]["isbn"]["help"]["fr"] = json!("Le numéro du code-barres.");
        catalog["types"][0]["inputs"][1]["help"]["fr"] = json!("Le numéro de l'étiquette.");
    })
    .expect("the minimal catalog is JSON");

    let read = read_each_input(&catalog, |catalog, input| {
        json!(["en", "fr", "de"].map(|language| catalog.help(input, language)))
    });

    assert_eq!(
        read,
        Ok(json!([
            [HELP_OF_THE_KIND, "Le numéro du code-barres.", null],
            [HELP_OF_THE_COPY, "Le numéro de l'étiquette.", null],
            [null, null, null]
        ]))
    );
}

#[test]
fn help_that_is_refused() {
    let too_long = "a".repeat(201);
    for place in ["/kinds/isbn/help", "/types/0/inputs/1/help"] {
        for (case, help) in [
            ("an empty text", ""),
            ("no letter", "100"),
            ("a line feed", "The number\nover the bar code."),
            ("a hidden character", "The num\u{200D}ber."),
            ("a brace", "The number {"),
            ("201 characters", too_long.as_str()),
        ] {
            let found = refusal_with(|catalog| put_help(catalog, place, json!({ "en": help })))
                .expect("the minimal catalog is JSON");

            assert_eq!(
                found,
                Some(refused("Catalog.Text", &format!("{place}/en"))),
                "{case} in {place}"
            );
        }

        let without_french = refusal_with(|catalog| {
            declare_languages(catalog, &["en", "fr"]);
            put_help(catalog, place, json!({ "en": HELP_OF_THE_KIND }));
        })
        .expect("the minimal catalog is JSON");
        assert_eq!(
            without_french,
            Some(refused("Catalog.Language", place)),
            "no French in {place}"
        );
    }

    // `é` takes two bytes, so a length in bytes gives another verdict.
    let longest = refusal_with(|catalog| {
        add_kinds_of_numbers(catalog);
        for kind in ["branch", "isbn", "floor", "length"] {
            catalog["kinds"][kind]["help"] = json!({ "en": "é".repeat(200) });
        }
        catalog["types"][0]["inputs"][1]["help"]["en"] = json!("é".repeat(200));
    })
    .expect("the minimal catalog is JSON");
    assert_eq!(
        longest, None,
        "200 characters in a kind of each form and in an input"
    );
}
