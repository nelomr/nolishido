// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "One reply ends one run".

use nolishido_engine::Cost;
use serde_json::{Value, json};

use crate::ended_run::{END, Ended, ShownReceipt, answered, end_time, ended, shown};
use crate::sample_library::{
    central_loans_request, json_reply, recorded_answer, request_in, sample_pack_with,
};

#[test]
fn from_a_question_type_to_a_receipt() {
    let recorded = recorded_answer("branch-loans", false).expect("two loans are recorded");
    let request = central_loans_request().expect("the question is planned");

    let run = request.finish(Ok(json_reply(recorded.response)), end_time());

    assert_eq!(ended(&run), Ended::answer(&recorded.lines));
    assert_eq!(
        shown(&run.receipt),
        ShownReceipt {
            publisher: "sample-publisher",
            pack: "sample-pack",
            version: 1,
            type_id: "branch-loans",
            at: END,
            requests: vec![(
                "api.example.org",
                "/v1/branches/central/loans",
                true,
                Cost::NoCharge
            )],
        }
    );
}

/// Gives each English text of `member` one in `pt-BR`, which is the same after `PT `.
fn add_portuguese(member: &mut Value) {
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
fn answer_in_the_language_of_the_plan() {
    let recorded = recorded_answer("branch-loans", true).expect("a refusal is recorded");
    let pack = sample_pack_with(|manifest| {
        add_portuguese(manifest);
        manifest["catalog"]["languages"] = json!(["en", "pt-BR"]);
    })
    .expect("the pack in two languages loads");
    let request = request_in(
        "PT-br",
        &pack,
        "branch-loans",
        &[("branch", "central"), ("most", "5.00")],
    )
    .expect("the question is planned");

    let run = request.finish(Ok(json_reply(recorded.response)), end_time());

    assert_eq!(
        (
            answered(&run).map(|answered| answered.answer().language.as_str()),
            ended(&run)
        ),
        (
            Some("pt-BR"),
            Ended::Answer {
                refused: true,
                lines: vec!["PT Your balance of 7.50 is over your limit".to_owned()],
            }
        )
    );
}
