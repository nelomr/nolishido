// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "What a plan shows".

use nolishido_engine::PlanRequest;
use serde_json::{Value, json};

use crate::built_engine::sample_engine;
use crate::sample_pack::{
    BRANCH_LOANS, sample_pack, sample_pack_with, say_what_is_taken_without_most,
};
use crate::shown_plan::{Shown, refused, shown, values};

#[test]
fn plan_of_a_type_with_a_path_and_a_query() {
    let pack = sample_pack().expect("the sample pack loads");
    let given = values(&[("copy", "QA76.north")]);

    let plan = sample_engine()
        .plan(&pack, &PlanRequest::new("copy-status", "EN", &given))
        .map_err(|refusal| refused(&refusal));

    assert_eq!(
        plan.as_ref().map(shown),
        Ok(Shown {
            publisher: "sample-publisher",
            pack: "sample-pack",
            version: 1,
            language: "en",
            type_id: "copy-status",
            title: "Where a copy is",
            scope: None,
            route: "/v1/copies",
            host: "api.example.org",
            address: "https://api.example.org/v1/copies?code=QA76&shelf=north",
            values: vec![(
                "copy",
                "The copy to find",
                "QA76.north",
                Some("QA76.north"),
                None
            )],
            left_out: vec![],
        })
    );
}

/// Puts the type `branch-loans` in a scope.
fn add_a_scope(manifest: &mut Value) {
    manifest["catalog"]["scopes"] = json!([{
        "id": "old-town",
        "title": { "en": "The old town" },
        "keywords": { "en": ["old town"] },
    }]);
    manifest["catalog"]["types"][BRANCH_LOANS]["scope"] = json!("old-town");
}

/// Gives each English text of `member` one in `pt-BR`, which is the same after `PT `.
pub fn add_portuguese(member: &mut Value) {
    match member {
        Value::Object(members) => {
            if let Some(english) = members.get("en").cloned() {
                members.insert("pt-BR".to_owned(), portuguese(&english));
            }
            members.values_mut().for_each(add_portuguese);
        }
        Value::Array(entries) => entries.iter_mut().for_each(add_portuguese),
        _ => {}
    }
}

fn portuguese(english: &Value) -> Value {
    match english {
        Value::String(text) => json!(format!("PT {text}")),
        Value::Array(texts) => texts.iter().map(portuguese).collect(),
        _ => Value::Null,
    }
}

#[test]
fn texts_of_a_type_with_a_scope_in_the_language_asked_for() {
    let pack = sample_pack_with(|manifest| {
        add_a_scope(manifest);
        say_what_is_taken_without_most(manifest);
        add_portuguese(manifest);
        manifest["catalog"]["languages"] = json!(["en", "pt-BR"]);
    })
    .expect("the pack in two languages loads");
    let given = values(&[("branch", "north")]);

    let plan = sample_engine()
        .plan(&pack, &PlanRequest::new("branch-loans", "PT-br", &given))
        .map_err(|refusal| refused(&refusal));

    assert_eq!(
        plan.as_ref().map(shown),
        Ok(Shown {
            publisher: "sample-publisher",
            pack: "sample-pack",
            version: 1,
            language: "pt-BR",
            type_id: "branch-loans",
            title: "PT Loans of a reader at a branch",
            scope: Some("PT The old town"),
            route: "/v1/branches/{branch}/loans",
            host: "api.example.org",
            address: "https://api.example.org/v1/branches/north/loans",
            values: vec![(
                "branch",
                "PT The branch to look up",
                "north",
                Some("north"),
                None
            )],
            left_out: vec![(
                "most",
                "PT The highest balance to accept",
                Some("PT Loans of any balance")
            )],
        })
    );
}
