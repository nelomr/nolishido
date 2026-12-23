// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "What is taken when an input is left out": the text, for people, of what is asked when an
//! input that is not required gets no value, only in a catalog of schema 2; it changes no request.

use nolishido_pack::parse_catalog;
use serde_json::{Value, json};

use crate::built_requests::{Refusal, request_of_type};
use crate::minimal_catalog::Edit;
use crate::sample_previews::{SAMPLE_CATALOG, sample_catalog_with};
use crate::{refusal, refused};

/// Makes the sample catalog one of schema 2 that says what is asked with no `most`, its second input.
fn say_what_is_asked_without_most(catalog: &mut Value) {
    catalog["catalog_schema"] = json!(2);
    catalog["types"][0]["inputs"][1]["when_left_out"] = json!({ "en": "Loans of any balance" });
}

/// The request of the loans at a branch with no `most`, or the refusal of `catalog`.
fn request_without_most(catalog: &str) -> Result<Result<String, Refusal>, (String, String)> {
    parse_catalog(catalog.as_bytes())
        .map(|catalog| request_of_type(&catalog, "branch-loans", &[("branch", "central")]))
        .map_err(|error| (error.code().to_owned(), error.at()))
}

#[test]
fn text_of_an_input_that_may_be_left_out() {
    let with_the_text =
        sample_catalog_with(say_what_is_asked_without_most).expect("the sample catalog is JSON");
    // `é` takes two bytes, so a length in bytes gives another verdict.
    let with_the_longest_text = sample_catalog_with(|catalog| {
        say_what_is_asked_without_most(catalog);
        catalog["types"][0]["inputs"][1]["when_left_out"]["en"] = json!("é".repeat(200));
    })
    .expect("the sample catalog is JSON");

    let request = Ok(Ok("/v1/branches/central/loans".to_owned()));
    assert_eq!(
        [
            with_the_text.as_str(),
            with_the_longest_text.as_str(),
            SAMPLE_CATALOG
        ]
        .map(request_without_most),
        [request.clone(), request.clone(), request]
    );
}

#[test]
fn text_that_is_refused() {
    let cases: [(&str, Edit, &str, &str); 7] = [
        (
            "an empty text",
            |catalog| catalog["types"][0]["inputs"][1]["when_left_out"]["en"] = json!(""),
            "Catalog.Text",
            "/types/0/inputs/1/when_left_out/en",
        ),
        (
            "no letter and no digit",
            |catalog| catalog["types"][0]["inputs"][1]["when_left_out"]["en"] = json!("..."),
            "Catalog.Text",
            "/types/0/inputs/1/when_left_out/en",
        ),
        (
            "a number alone",
            |catalog| catalog["types"][0]["inputs"][1]["when_left_out"]["en"] = json!("100"),
            "Catalog.Text",
            "/types/0/inputs/1/when_left_out/en",
        ),
        (
            "201 letters",
            |catalog| {
                catalog["types"][0]["inputs"][1]["when_left_out"]["en"] = json!("a".repeat(201));
            },
            "Catalog.Text",
            "/types/0/inputs/1/when_left_out/en",
        ),
        (
            "a text in no declared language",
            |catalog| {
                catalog["types"][0]["inputs"][1]["when_left_out"] =
                    json!({ "fr": "Tous les emprunts" });
            },
            "Catalog.Language",
            "/types/0/inputs/1/when_left_out",
        ),
        (
            "a required input",
            |catalog| {
                catalog["types"][0]["inputs"][0]["when_left_out"] =
                    json!({ "en": "Loans at any branch" });
            },
            "Catalog.Shape",
            "/types/0/inputs/0/when_left_out",
        ),
        (
            "schema 1",
            |catalog| catalog["catalog_schema"] = json!(1),
            "Catalog.Shape",
            "/types/0/inputs/1/when_left_out",
        ),
    ];

    for (case, edit, code, place) in cases {
        let catalog = sample_catalog_with(|catalog| {
            say_what_is_asked_without_most(catalog);
            edit(catalog);
        })
        .expect("the sample catalog is JSON");

        assert_eq!(refusal(&catalog), Some(refused(code, place)), "{case}");
    }
}
