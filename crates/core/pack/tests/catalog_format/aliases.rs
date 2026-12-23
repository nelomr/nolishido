// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Aliases": a name stands for a value of its kind, unless the kind accepts it as given.

use serde_json::json;

use crate::built_requests::{request_of, take_only_query_inputs};
use crate::rendered_answers::catalog_with;

#[test]
fn name_of_two_words_becomes_its_code() {
    let one_alias = catalog_with(|catalog| {
        catalog["kinds"]["branch"]["aliases"] = json!({ "Central Library": "central" });
    })
    .expect("the catalog is accepted");
    let two_accented_aliases = catalog_with(|catalog| {
        catalog["kinds"]["branch"]["aliases"] = json!({ "École": "central", "école": "north" });
    })
    .expect("the catalog is accepted");

    assert_eq!(
        [
            request_of(&one_alias, &[("branch", "central library")]),
            request_of(&two_accented_aliases, &[("branch", "École")]),
            request_of(&two_accented_aliases, &[("branch", "école")]),
        ],
        [
            Ok("/v1/branches/central".to_owned()),
            Ok("/v1/branches/central".to_owned()),
            Ok("/v1/branches/north".to_owned()),
        ]
    );
}

#[test]
fn accepted_value_is_not_an_alias() {
    let catalog = catalog_with(|catalog| {
        catalog["kinds"]["shelf"] = json!({
            "is": "choice", "values": ["law", "LAW"], "hint": { "en": "A shelf" },
            "aliases": { "Law": "LAW" }
        });
        take_only_query_inputs(catalog, &[("shelf", "shelf")]);
    })
    .expect("the catalog is accepted");

    assert_eq!(
        ["law", "LAW", "Law"].map(|shelf| request_of(&catalog, &[("shelf", shelf)])),
        [
            Ok("/v1/rooms?shelf=law".to_owned()),
            Ok("/v1/rooms?shelf=LAW".to_owned()),
            Ok("/v1/rooms?shelf=LAW".to_owned()),
        ]
    );
}
