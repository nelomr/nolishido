// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirements "Reading aids of an input" and "Words of a reading aid": the words that help to read the
//! value of an input from a question, only in a catalog of schema 2, with the languages, the limits and the
//! safe texts of any other list of words.

use serde_json::{Value, json};

use crate::built_requests::{Refusal, request_of_type};
use crate::minimal_catalog::{
    MINIMAL_CATALOG, append, append_query_input, declare_languages, minimal_catalog_with,
};
use crate::sample_previews::sample_catalog_with;
use crate::{refusal, refused};

/// The place of the input that takes the aids.
const INPUT: &str = "/types/0/inputs/0";

/// The aids that hold words.
const AIDS_OF_WORDS: [&str; 2] = ["marks", "not_beside"];

/// The minimal catalog with `catalog_schema` `schema` and the aid `aid`, as `value`, in its input.
fn catalog_with_aid(schema: u64, aid: &str, value: &Value) -> Result<String, serde_json::Error> {
    minimal_catalog_with(|catalog| {
        catalog["catalog_schema"] = json!(schema);
        catalog["types"][0]["inputs"][0][aid] = value.clone();
    })
}

/// The minimal catalog in schema 2 and in English and French, with the aid `aid`, as `value`, in its input.
fn bilingual_catalog_with_aid(aid: &str, value: &Value) -> Result<String, serde_json::Error> {
    minimal_catalog_with(|catalog| {
        catalog["catalog_schema"] = json!(2);
        declare_languages(catalog, &["en", "fr"]);
        catalog["types"][0]["inputs"][0][aid] = value.clone();
    })
}

/// The text of the minimal catalog in schema 2, whose input holds `member` at the start of line 41.
fn with_input_member(member: &str) -> String {
    MINIMAL_CATALOG
        .replace(r#""catalog_schema": 1"#, r#""catalog_schema": 2"#)
        .replace(
            r#""kind": "branch","#,
            &format!("\"kind\": \"branch\",\n{member},"),
        )
}

/// Makes the sample catalog one of schema 2 whose loans take a library card and a fine.
fn take_card_and_fine(catalog: &mut Value) {
    catalog["catalog_schema"] = json!(2);
    catalog["kinds"]["card"] = json!({
        "is": "pattern", "pattern": "[A-Z]-[0-9]{4}", "hint": { "en": "The number of a library card" }
    });
    append_query_input(catalog, "card", "card");
    append_query_input(catalog, "fine", "amount");
}

/// As `take_card_and_fine`, with the three aids in those two inputs.
pub fn take_card_and_fine_with_aids(catalog: &mut Value) {
    take_card_and_fine(catalog);
    let inputs = &mut catalog["types"][0]["inputs"];
    inputs[2]["marks"] = json!({ "en": ["card"] });
    inputs[2]["only_marked"] = json!(true);
    inputs[3]["not_beside"] = json!({ "en": ["cents"] });
}

/// The request of the loans at a branch for a card and a fine, or the code of the refusal of `catalog`.
fn request_with_card_and_fine(catalog: &str) -> Result<Result<String, Refusal>, String> {
    nolishido_pack::parse_catalog(catalog.as_bytes())
        .map(|catalog| {
            request_of_type(
                &catalog,
                "branch-loans",
                &[("branch", "central"), ("card", "A-1044"), ("fine", "2.50")],
            )
        })
        .map_err(|error| error.code().to_owned())
}

#[test]
fn catalog_with_the_three_aids_is_accepted() {
    let catalog =
        sample_catalog_with(take_card_and_fine_with_aids).expect("the sample catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}

#[test]
fn aids_in_schema_1_are_refused() {
    for (aid, value) in [
        ("marks", json!({ "en": ["branch"] })),
        ("only_marked", json!(true)),
        ("only_marked", json!(false)),
        ("not_beside", json!({ "en": ["metres"] })),
    ] {
        let catalog = catalog_with_aid(1, aid, &value).expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", &format!("{INPUT}/{aid}"))),
            "{aid} as {value}"
        );
    }
}

#[test]
fn aid_of_the_wrong_form_is_refused() {
    for (member, place) in [
        (r#""marks": ["branch"]"#, "line 41, column 9"),
        (r#""only_marked": "true""#, "line 41, column 21"),
        (r#""not_beside": null"#, "line 41, column 18"),
        (r#""marks": null"#, "line 41, column 13"),
        (r#""only_marked": null"#, "line 41, column 19"),
    ] {
        assert_eq!(
            refusal(&with_input_member(member)),
            Some(refused("Catalog.Shape", place)),
            "{member}"
        );
    }
}

#[test]
fn aid_or_language_given_twice_is_refused() {
    for (case, member, place) in [
        (
            "marks",
            r#""marks": { "en": ["branch"] }, "marks": { "en": ["desk"] }"#,
            "line 41, column 38",
        ),
        (
            "a language of marks",
            r#""marks": { "en": ["branch"], "en": ["desk"] }"#,
            "line 41, column 45",
        ),
        (
            "a language of not_beside",
            r#""not_beside": { "en": ["metres"], "en": ["days"] }"#,
            "line 41, column 50",
        ),
    ] {
        assert_eq!(
            refusal(&with_input_member(member)),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
}

#[test]
fn too_many_words_are_refused() {
    for aid in AIDS_OF_WORDS {
        let over_the_limit = refused("Catalog.Limit", &format!("{INPUT}/{aid}/en"));
        for (amount, expected) in [(1_000, None), (1_001, Some(over_the_limit))] {
            let words: Vec<String> = (0..amount).map(|index| format!("desk {index}")).collect();
            let catalog = catalog_with_aid(2, aid, &json!({ "en": words }))
                .expect("the minimal catalog is JSON");

            assert_eq!(refusal(&catalog), expected, "{amount} words of {aid}");
        }
    }
}

#[test]
fn aids_do_not_judge_a_given_value() {
    let with_aids =
        sample_catalog_with(take_card_and_fine_with_aids).expect("the sample catalog is JSON");
    let without_aids = sample_catalog_with(take_card_and_fine).expect("the sample catalog is JSON");

    let request = Ok(Ok(
        "/v1/branches/central/loans?card=A-1044&fine=2.50".to_owned()
    ));
    assert_eq!(
        [with_aids, without_aids].map(|catalog| request_with_card_and_fine(&catalog)),
        [request.clone(), request]
    );
}

#[test]
fn one_mark_for_two_inputs_or_two_types_is_accepted() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["catalog_schema"] = json!(2);
        append_query_input(catalog, "nearby", "branch");
        for index in 0..2 {
            catalog["types"][0]["inputs"][index]["marks"] = json!({ "en": ["from"] });
        }
        let mut second_type = catalog["types"][0].clone();
        second_type["id"] = json!("branch-address");
        append(&mut catalog["types"], second_type);
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}

#[test]
fn language_with_no_word_for_an_aid() {
    for aid in AIDS_OF_WORDS {
        let empty_in_french = bilingual_catalog_with_aid(aid, &json!({ "en": ["desk"], "fr": [] }))
            .expect("the minimal catalog is JSON");
        let empty_in_both = bilingual_catalog_with_aid(aid, &json!({ "en": [], "fr": [] }))
            .expect("the minimal catalog is JSON");
        let empty_in_the_only_one =
            catalog_with_aid(2, aid, &json!({ "en": [] })).expect("the minimal catalog is JSON");

        assert_eq!(refusal(&empty_in_french), None, "{aid} empty in French");
        for (case, catalog) in [
            ("in both languages", empty_in_both),
            ("in the only language", empty_in_the_only_one),
        ] {
            assert_eq!(
                refusal(&catalog),
                Some(refused("Catalog.Shape", &format!("{INPUT}/{aid}"))),
                "{aid} empty {case}"
            );
        }
    }
}

#[test]
fn aid_without_one_of_the_languages_is_refused() {
    for (aid, value) in [
        ("not_beside", json!({ "en": ["metres"] })),
        ("marks", json!({})),
    ] {
        let catalog = bilingual_catalog_with_aid(aid, &value).expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Language", &format!("{INPUT}/{aid}"))),
            "{aid} as {value}"
        );
    }
}

#[test]
fn aid_in_an_undeclared_language_is_refused() {
    for (aid, value) in [
        ("marks", json!({ "en": ["branch"], "fr": ["agence"] })),
        ("not_beside", json!({ "en": ["metres"], "fr": [] })),
    ] {
        let catalog = catalog_with_aid(2, aid, &value).expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Language", &format!("{INPUT}/{aid}"))),
            "{aid} as {value}"
        );
    }
}

#[test]
fn unsafe_or_useless_word_is_refused() {
    let too_long = "a".repeat(1_001);
    for (case, aid, words, index) in [
        ("an empty mark", "marks", json!([""]), 0),
        (
            "an invisible character",
            "marks",
            json!(["bran\u{200B}ch"]),
            0,
        ),
        ("a sign alone", "not_beside", json!(["%"]), 0),
        ("signs after a word", "marks", json!(["branch", "- #"]), 1),
        ("1,001 characters", "not_beside", json!([too_long]), 0),
        ("a brace", "marks", json!(["{branch}"]), 0),
    ] {
        let catalog =
            catalog_with_aid(2, aid, &json!({ "en": words })).expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused(
                "Catalog.Text",
                &format!("{INPUT}/{aid}/en/{index}")
            )),
            "{case}"
        );
    }
}

#[test]
fn word_of_blank_letters_is_refused() {
    let blank_letters = "\u{115F}\u{1160}\u{3164}\u{FFA0}\u{13441}\u{13442}";
    for (case, aid, word, is_refused) in [
        ("a blank mark", "marks", blank_letters, true),
        ("a blank not_beside", "not_beside", blank_letters, true),
        ("a mark that shows a letter", "marks", "\u{3164}a", false),
    ] {
        let catalog = catalog_with_aid(2, aid, &json!({ "en": [word] }))
            .expect("the minimal catalog is JSON");

        let expected = is_refused.then(|| refused("Catalog.Text", &format!("{INPUT}/{aid}/en/0")));
        assert_eq!(refusal(&catalog), expected, "{case}");
    }
}

#[test]
fn word_with_a_letter_or_a_digit_of_any_script_is_accepted() {
    for word in [
        "library card",
        "no.",
        "7",
        "\u{043E}\u{0442}",
        "\u{304B}\u{3089}",
        "\u{0663}",
        "\u{0645}\u{06CC}\u{200C}\u{0634}\u{0648}\u{062F}",
    ] {
        for aid in AIDS_OF_WORDS {
            let catalog = catalog_with_aid(2, aid, &json!({ "en": [word] }))
                .expect("the minimal catalog is JSON");

            assert_eq!(refusal(&catalog), None, "{word} in {aid}");
        }
    }
}
