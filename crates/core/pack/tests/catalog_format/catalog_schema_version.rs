// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Catalog schema version": `catalog_schema` is the integer 1, 2 or 3, judged before any other
//! member.

use serde_json::json;

use crate::built_requests::{Refusal, request_of_type};
use crate::minimal_catalog::minimal_catalog_with;
use crate::rendered_answers::{Lines, lines_of_type, text_lines};
use crate::sample_previews::{SAMPLE_CATALOG, sample_catalog_with};
use crate::{refusal, refused};

/// The answer and the request of the loans at a branch, or the code of the refusal of `catalog`.
fn answer_and_request(catalog: &str) -> Result<(Lines, Result<String, Refusal>), String> {
    let response = r#"{
        "reader": { "name": "Ada Reed" }, "count": 1, "penalty": null,
        "loans": [{ "title": "Dune", "due": "2030-02-01", "state": "on_loan" }]
    }"#;
    nolishido_pack::parse_catalog(catalog.as_bytes())
        .map(|catalog| {
            (
                lines_of_type(&catalog, "branch-loans", response),
                request_of_type(&catalog, "branch-loans", &[("branch", "Main Desk")]),
            )
        })
        .map_err(|error| error.code().to_owned())
}

#[test]
fn sample_catalog_is_accepted() {
    assert_eq!(refusal(SAMPLE_CATALOG), None);
}

#[test]
fn same_catalog_in_both_schemas() {
    let [schema_2, schema_3] = [2, 3].map(|schema| {
        sample_catalog_with(|catalog| catalog["catalog_schema"] = json!(schema))
            .expect("the sample catalog is JSON")
    });

    for (schema, catalog) in [(1, SAMPLE_CATALOG), (2, &schema_2), (3, &schema_3)] {
        assert_eq!(
            answer_and_request(catalog),
            Ok((
                Ok(text_lines(&[
                    "Ada Reed has 1 books on loan",
                    "- Dune until 2030-02-01, On loan",
                    "Penalty of Ada Reed: none",
                ])),
                Ok("/v1/branches/central/loans".to_owned()),
            )),
            "schema {schema}"
        );
    }
}

#[test]
fn unknown_catalog_schema_is_refused() {
    let later_schema = minimal_catalog_with(|catalog| {
        catalog["catalog_schema"] = json!(4);
        catalog["seasons"] = json!(["summer"]);
    })
    .expect("the minimal catalog is JSON");
    let negative_schema = minimal_catalog_with(|catalog| catalog["catalog_schema"] = json!(-1))
        .expect("the minimal catalog is JSON");

    for (case, catalog) in [
        ("schema 4 with a member schema 3 lacks", later_schema),
        ("schema -1", negative_schema),
    ] {
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.UnknownSchema", "/catalog_schema")),
            "{case}"
        );
    }
}

#[test]
fn catalog_without_a_schema_is_refused() {
    let fraction = minimal_catalog_with(|catalog| catalog["catalog_schema"] = json!(1.0))
        .expect("the minimal catalog is JSON");

    for (case, catalog, place) in [
        ("an empty catalog object", "{}", "line 1, column 2"),
        ("schema 1.0", fraction.as_str(), "/catalog_schema"),
    ] {
        assert_eq!(
            refusal(catalog),
            Some(refused("Catalog.Shape", place)),
            "{case}"
        );
    }
}
