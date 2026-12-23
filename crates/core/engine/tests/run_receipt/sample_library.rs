// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The sample pack of a library and the answers recorded for it, both as `nolishido-pack` keeps them, and
//! the requests of its plans.

use std::error::Error;
use std::sync::Arc;

use nolishido_engine::{
    Engine, HttpReply, InputGuard, PlanRefusal, PlanRequest, PlannedRequest, ValueCheck,
};
use nolishido_pack::VerifiedPack;
use serde_json::Value;

use crate::signed_pack::loaded;

const SAMPLE_PACK: &str = include_str!("../../../pack/tests/golden/sample_pack.json");
const SAMPLE_PREVIEWS: &str = include_str!("../../../pack/tests/golden/sample_previews.json");

/// An engine with the one module that the sample pack requires, whose check denies nothing.
fn sample_engine() -> Engine {
    Engine::new(
        InputGuard::new(vec![]),
        vec![ValueCheck::new("sample-module", |_, _| true)],
    )
}

/// The sample pack changed by `edit`, signed and loaded.
pub fn sample_pack_with(
    edit: impl FnOnce(&mut Value),
) -> Result<Arc<VerifiedPack>, Box<dyn Error>> {
    let mut manifest: Value = serde_json::from_str(SAMPLE_PACK)?;
    edit(&mut manifest);
    Ok(loaded(&manifest, &sample_engine().modules())?)
}

/// The request of the plan, shown in `language`, of the type `type_id` of `pack` with the values `given`.
pub fn request_in(
    language: &str,
    pack: &Arc<VerifiedPack>,
    type_id: &str,
    given: &[(&str, &str)],
) -> Result<PlannedRequest, PlanRefusal> {
    let inputs = given
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    let plan = sample_engine().plan(pack, &PlanRequest::new(type_id, language, &inputs))?;
    Ok(plan.into_request())
}

/// The request for the loans at the branch `central` of the sample pack.
pub fn central_loans_request() -> Result<PlannedRequest, Box<dyn Error>> {
    let pack = sample_pack_with(|_| {})?;
    Ok(request_in(
        "en",
        &pack,
        "branch-loans",
        &[("branch", "central")],
    )?)
}

/// An answer as it was recorded.
pub struct RecordedAnswer {
    pub response: String,
    pub lines: Vec<String>,
}

/// The first answer recorded for the type `type_id` that is a refusal of its own rules, or that is none, as
/// `refused` says. Of `branch-loans`, the one that is none has two loans.
pub fn recorded_answer(type_id: &str, refused: bool) -> Result<RecordedAnswer, Box<dyn Error>> {
    let previews: Value = serde_json::from_str(SAMPLE_PREVIEWS)?;
    let answer = previews["answers"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|answer| answer["type"] == type_id && answer["refused"] == refused)
        .ok_or("no answer was recorded for the type")?;
    Ok(RecordedAnswer {
        response: text_of(&answer["response"]),
        lines: answer["lines"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|line| text_of(&line["text"]))
            .collect(),
    })
}

fn text_of(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

/// The reply of status 200 and type `application/json` with `body`.
pub fn json_reply(body: impl Into<Vec<u8>>) -> HttpReply {
    HttpReply::new(200, body.into()).with_content_type("application/json")
}
