// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Routes": a route is made of segments that no URL parser rewrites, and its placeholders
//! are the path inputs of its type.

use serde_json::json;

use crate::minimal_catalog::{Edit, append, minimal_catalog_with};
use crate::{refusal, refused};

#[test]
fn unsafe_route_is_refused() {
    let long_route = format!("/{}", "a".repeat(512));

    for route in [
        "https://api.example.org/v1",
        "//evil.example/x",
        r"/\evil.example/x",
        "/v1/../x",
        "/v1/%2e%2e/x",
        "/v1//x",
        "/v1/",
        "/v1/x?y",
        &long_route,
    ] {
        // With no path input, a route needs no placeholder, so its text is the only fault.
        let catalog = minimal_catalog_with(|catalog| {
            catalog["types"][0]["inputs"] = json!([]);
            catalog["types"][0]["routes"] = json!([route]);
        })
        .expect("the minimal catalog is JSON");

        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Route", "/types/0/routes/0")),
            "{route}"
        );
    }
}

#[test]
fn route_and_path_inputs_that_differ_are_refused() {
    let cases: [(&str, Edit); 3] = [
        ("a placeholder no path input fills", |catalog| {
            catalog["types"][0]["routes"] = json!(["/v1/branches/{branch}/rooms/{room}"]);
        }),
        ("a path input the route does not name", |catalog| {
            let mut other_input = catalog["types"][0]["inputs"][0].clone();
            other_input["name"] = json!("other");
            other_input["send"]["name"] = json!("other");
            append(&mut catalog["types"][0]["inputs"], other_input);
        }),
        ("a repeated placeholder", |catalog| {
            catalog["types"][0]["routes"] = json!(["/v1/branches/{branch}/near/{branch}"]);
        }),
    ];

    for (case, edit) in cases {
        let catalog = minimal_catalog_with(edit).expect("the minimal catalog is JSON");
        assert_eq!(
            refusal(&catalog),
            Some(refused("Catalog.Route", "/types/0/routes/0")),
            "{case}"
        );
    }
}

#[test]
fn route_of_512_characters_is_accepted() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["types"][0]["inputs"] = json!([]);
        catalog["types"][0]["routes"] = json!([format!("/{}", "a".repeat(511))]);
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(refusal(&catalog), None);
}

#[test]
fn segment_of_one_dot_is_refused() {
    let catalog = minimal_catalog_with(|catalog| {
        catalog["types"][0]["inputs"] = json!([]);
        catalog["types"][0]["routes"] = json!(["/v1/./x"]);
    })
    .expect("the minimal catalog is JSON");

    assert_eq!(
        refusal(&catalog),
        Some(refused("Catalog.Route", "/types/0/routes/0"))
    );
}
