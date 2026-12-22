// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Catalog schema version": `catalog_schema` is the integer 1, judged before any other
//! member.

use serde_json::json;

use crate::minimal_catalog::minimal_catalog_with;
use crate::sample_previews::SAMPLE_CATALOG;
use crate::{refusal, refused};

#[test]
fn sample_catalog_is_accepted() {
    assert_eq!(refusal(SAMPLE_CATALOG), None);
}

#[test]
fn unknown_catalog_schema_is_refused() {
    let later_schema = minimal_catalog_with(|catalog| {
        catalog["catalog_schema"] = json!(2);
        catalog["seasons"] = json!(["summer"]);
    })
    .expect("the minimal catalog is JSON");
    let negative_schema = minimal_catalog_with(|catalog| catalog["catalog_schema"] = json!(-1))
        .expect("the minimal catalog is JSON");

    for (case, catalog) in [
        ("schema 2 with a member schema 1 lacks", later_schema),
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
