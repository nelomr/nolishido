// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "What each mode shows".

use nolishido_engine::Detail;
use nolishido_pack::{AnswerLine, LinePiece, Mode};
use serde_json::json;

use crate::ended_run::{Ended, answered, end_time, ended, shown};
use crate::sample_library::{
    central_loans_request, json_reply, recorded_answer, request_in, sample_pack_with,
};

/// The response of two loans as people read it.
const READABLE_RESPONSE: &str = r#"{
  "balance": "2.50",
  "count": 2,
  "loans": [
    {
      "due": "2030-02-01",
      "short_title": "Dune",
      "state": "on_loan",
      "title": "Dune: a novel"
    },
    {
      "due": "2030-02-08",
      "state": "due_soon",
      "title": "Emma"
    }
  ],
  "penalty": {
    "amount": "2.50",
    "since": "2030-01-02"
  },
  "reader": {
    "name": "Ada Reed"
  }
}"#;

/// The label, the path and the text of each value of the first line of `detail`.
fn values_of_the_first_line<'d>(detail: &Detail<'d>) -> Vec<(Option<&'d str>, &'d str, &'d str)> {
    let first_line = match detail {
        Detail::Values(lines) => lines.first(),
        _ => None,
    };
    let pieces = match first_line {
        Some(AnswerLine::Text { pieces, .. }) => pieces.as_slice(),
        _ => &[],
    };
    pieces
        .iter()
        .filter_map(|piece| match piece {
            LinePiece::Value {
                label, path, text, ..
            } => Some((label.as_deref(), path.as_str(), text.as_str())),
            _ => None,
        })
        .collect()
}

#[test]
fn modes_of_an_answer() {
    let recorded = recorded_answer("branch-loans", false).expect("two loans are recorded");
    let pack = sample_pack_with(|manifest| {
        let catalog = &mut manifest["catalog"];
        catalog["catalog_schema"] = json!(2);
        catalog["types"][0]["answer"][0]["values"]["count"]["label"] =
            json!({ "en": "Books on loan" });
    })
    .expect("the pack with a label loads");
    let request = request_in("en", &pack, "branch-loans", &[("branch", "central")])
        .expect("the question is planned");

    let run = request.finish(Ok(json_reply(recorded.response)), end_time());

    let detail = |mode| answered(&run).map(|answered| answered.detail(mode));
    let lines = answered(&run).map(|answered| Detail::Values(&answered.answer().lines));
    let balanced = detail(Mode::Balanced);
    assert_eq!(detail(Mode::Minimal), Some(Detail::Nothing));
    assert!(
        balanced == lines,
        "`balanced` gives the lines of the answer"
    );
    assert_eq!(
        balanced.as_ref().map(values_of_the_first_line),
        Some(vec![
            (None, "reader.name", "Ada Reed"),
            (Some("Books on loan"), "count", "2"),
        ])
    );
    let response = match detail(Mode::Extended) {
        Some(Detail::Response(text)) => text,
        _ => String::new(),
    };
    assert_eq!(response, READABLE_RESPONSE);
}

#[test]
fn refusal_of_the_types_own_rule() {
    let recorded = recorded_answer("branch-loans", true).expect("a refusal is recorded");
    let pack = sample_pack_with(|_| {}).expect("the sample pack loads");
    let request = request_in(
        "en",
        &pack,
        "branch-loans",
        &[("branch", "central"), ("most", "5.00")],
    )
    .expect("the question is planned");

    let run = request.finish(Ok(json_reply(recorded.response)), end_time());

    assert_eq!(
        ended(&run),
        Ended::Answer {
            refused: true,
            lines: vec!["Your balance of 7.50 is over your limit".to_owned()],
        }
    );
    assert_eq!(
        [Mode::Minimal, Mode::Balanced, Mode::Extended]
            .map(|mode| answered(&run).map(|answered| answered.detail(mode))),
        [
            Some(Detail::Nothing),
            Some(Detail::Nothing),
            Some(Detail::Nothing),
        ]
    );
    let requests = shown(&run.receipt).requests;
    assert_eq!(
        requests.iter().map(|request| request.2).collect::<Vec<_>>(),
        [true],
        "a refusal is an answer, so its request succeeded"
    );
}

/// `response`, an object, with one more member: 99,000 zeros inside 100 lists. Each zero takes two bytes of
/// it and over 200 of its readable text.
fn with_deep_zeros(response: &str) -> String {
    let members = response.strip_suffix('}').unwrap_or(response);
    let zeros = vec!["0"; 99_000].join(",");
    let (opened, closed) = ("[".repeat(100), "]".repeat(100));
    format!(r#"{members},"zeros":{opened}{zeros}{closed}}}"#)
}

#[test]
fn response_that_is_too_large_to_show() {
    let recorded = recorded_answer("branch-loans", false).expect("two loans are recorded");
    let request = central_loans_request().expect("the question is planned");
    let reply = json_reply(with_deep_zeros(&recorded.response));

    let run = request.finish(Ok(reply), end_time());

    let extended = answered(&run).map(|answered| answered.detail(Mode::Extended));
    assert_eq!(ended(&run), Ended::answer(&recorded.lines));
    assert!(
        extended == Some(Detail::ResponseTooLarge),
        "`extended` says that the response is too large to show"
    );
}
