// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirements "Label of a value" and "Text of a label": the name of a value for people, only in a catalog
//! of schema 2 or 3 and never inside a group, which changes no line of an answer.

use nolishido_pack::parse_catalog;
use serde_json::{Value, json};

use crate::minimal_catalog::{declare_languages, minimal_catalog_with};
use crate::rendered_answers::Lines;
use crate::sample_previews::{AnswerCase, sample_catalog_with, sample_previews};
use crate::seen_line::seen_lines;
use crate::{refusal, refused};

/// The value of the minimal catalog that takes the label.
const VALUE: &str = "/types/0/answer/0/values/open";

/// Makes the sample catalog one of `schema` with a label in a value of a text block, in one of a `rows`
/// block, in a group and in a value of a refusal rule.
fn label_four_values(catalog: &mut Value, schema: u64) {
    catalog["catalog_schema"] = json!(schema);
    let loans = &mut catalog["types"][0];
    loans["answer"][0]["values"]["reader"]["label"] = json!({ "en": "Name of the reader" });
    loans["answer"][1]["values"]["due"]["label"] = json!({ "en": "Day to return it" });
    loans["answer"][2]["values"]["penalty"]["label"] = json!({ "en": "Penalty to pay" });
    loans["refusals"][0]["answer"][0]["values"]["balance"]["label"] = json!({ "en": "Balance" });
}

/// The answers of `catalog` to the recorded `cases`, or the refusal of `catalog`.
fn answers_to(catalog: &str, cases: &[AnswerCase]) -> Result<Vec<Lines>, (String, String)> {
    let catalog =
        parse_catalog(catalog.as_bytes()).map_err(|error| (error.code().to_owned(), error.at()))?;
    Ok(cases
        .iter()
        .map(|case| {
            case.rendered(&catalog, &case.language)
                .map(|answer| seen_lines(answer.lines))
                .map_err(|error| error.code())
        })
        .collect())
}

/// Makes the minimal catalog one of schema 2 whose value has the label `label`.
fn label_the_value(catalog: &mut Value, label: &Value) {
    catalog["catalog_schema"] = json!(2);
    catalog["types"][0]["answer"][0]["values"]["open"]["label"] = label.clone();
}

/// Gives the minimal catalog four lists of 512 keywords of 512 characters, which are 1,048,576.
fn hold_the_most_keywords(catalog: &mut Value) {
    let keywords = json!({ "en": vec!["a".repeat(512); 512] });
    catalog["types"][0]["keywords"] = keywords.clone();
    catalog["scopes"] = ["coast", "hills", "river"]
        .iter()
        .map(|id| json!({ "id": id, "title": { "en": "A part" }, "keywords": keywords }))
        .collect();
}

#[test]
fn labels_where_they_have_a_meaning_are_accepted() {
    let cases = sample_previews().expect("the previews are read").answers;
    for schema in [2, 3] {
        let catalog = sample_catalog_with(|catalog| label_four_values(catalog, schema))
            .expect("the sample catalog is JSON");

        let lines_without_labels = cases.iter().map(|case| Ok(case.lines())).collect();
        assert_eq!(
            answers_to(&catalog, &cases),
            Ok(lines_without_labels),
            "schema {schema}"
        );
    }
}

#[test]
fn label_where_it_has_no_meaning_is_refused() {
    let in_schema_1 = sample_catalog_with(|catalog| {
        catalog["types"][0]["answer"][0]["values"]["reader"]["label"] =
            json!({ "en": "Name of the reader" });
    })
    .expect("the sample catalog is JSON");
    let group_in_schema_1 = sample_catalog_with(|catalog| {
        catalog["types"][0]["answer"][2]["values"]["penalty"]["label"] =
            json!({ "en": "Penalty to pay" });
    })
    .expect("the sample catalog is JSON");
    let inside_a_group = sample_catalog_with(|catalog| {
        catalog["catalog_schema"] = json!(2);
        catalog["types"][0]["answer"][2]["values"]["penalty"]["values"]["since"]["label"] =
            json!({ "en": "First day of the penalty" });
    })
    .expect("the sample catalog is JSON");

    for (case, catalog, place) in [
        (
            "in schema 1",
            in_schema_1,
            "/types/0/answer/0/values/reader/label",
        ),
        (
            "on a group in schema 1",
            group_in_schema_1,
            "/types/0/answer/2/values/penalty/label",
        ),
        (
            "inside a group",
            inside_a_group,
            "/types/0/answer/2/values/penalty/values/since/label",
        ),
    ] {
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
}

#[test]
fn unsafe_or_long_label_is_refused() {
    let too_long = "a".repeat(101);
    for (case, label) in [
        ("an empty text", ""),
        ("no letter and no digit", "..."),
        ("a number alone", "100"),
        ("an invisible character", "Op\u{200D}en"),
        ("a line break", "Open\nnow"),
        ("a brace", "Open{"),
        ("101 letters", too_long.as_str()),
    ] {
        let catalog =
            minimal_catalog_with(|catalog| label_the_value(catalog, &json!({ "en": label })))
                .expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Text", &format!("{VALUE}/label/en"))),
            "{case}"
        );
    }
}

#[test]
fn longest_label_is_accepted() {
    // `é` takes two bytes, so a length in bytes gives another verdict.
    let label = json!({ "en": "é".repeat(100) });
    let catalog = minimal_catalog_with(|catalog| label_the_value(catalog, &label))
        .expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}

#[test]
fn label_without_one_of_the_languages_is_refused() {
    for label in [json!({ "en": "Open" }), json!({})] {
        let catalog = minimal_catalog_with(|catalog| {
            declare_languages(catalog, &["en", "fr"]);
            label_the_value(catalog, &label);
        })
        .expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Language", &format!("{VALUE}/label"))),
            "{label}"
        );
    }
}

#[test]
fn labels_are_not_counted_as_words() {
    let catalog = minimal_catalog_with(|catalog| {
        hold_the_most_keywords(catalog);
        label_the_value(catalog, &json!({ "en": "Open" }));
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}
