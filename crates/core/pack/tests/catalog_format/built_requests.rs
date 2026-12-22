// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The requests built for the question type of a catalog, and how they are compared: by their whole
//! text, or by the code of their refusal and the input it names; and the question types they are built
//! for.

use nolishido_pack::{Catalog, PreviewError, build_request};
use serde_json::{Value, json};

use crate::minimal_catalog::{append, append_query_input};
use crate::rendered_answers::given_inputs;

/// The code of a refusal and the input it names, if any.
pub type Refusal = (&'static str, Option<String>);

/// The request for `inputs`, each a name and its value.
pub fn request_of(catalog: &Catalog, inputs: &[(&str, &str)]) -> Result<String, Refusal> {
    request_of_type(catalog, "branch-hours", inputs)
}

/// As `request_of`, for the question type `type_id`.
pub fn request_of_type(
    catalog: &Catalog,
    type_id: &str,
    inputs: &[(&str, &str)],
) -> Result<String, Refusal> {
    build_request(catalog, type_id, &given_inputs(inputs)).map_err(|error| refusal_parts(&error))
}

/// What a scenario compares of the refusal `error`.
pub fn refusal_parts(error: &PreviewError) -> Refusal {
    (error.code(), error.input().map(str::to_owned))
}

/// The refusal a scenario expects for a value that does not fit `input`.
pub fn wrong_value(input: &str) -> Refusal {
    ("Input.Value", Some(input.to_owned()))
}

/// Gives the question type the route `/v1/rooms` and, as its only inputs, the optional query inputs
/// `inputs`, each a name and its kind.
pub fn take_only_query_inputs(catalog: &mut Value, inputs: &[(&str, &str)]) {
    catalog["types"][0]["routes"] = json!(["/v1/rooms"]);
    catalog["types"][0]["inputs"] = json!([]);
    for (name, kind) in inputs {
        append_query_input(catalog, name, kind);
    }
}

/// Adds to the question type the optional decimal input `most`, which is not sent: a rule refuses a
/// `fine` over it.
pub fn append_unsent_limit(catalog: &mut Value) {
    catalog["kinds"]["amount"] = json!({ "is": "decimal", "hint": { "en": "An amount" } });
    append(
        &mut catalog["types"][0]["inputs"],
        json!({
            "name": "most", "kind": "amount", "required": false,
            "description": { "en": "The highest fine to accept" }
        }),
    );
    catalog["types"][0]["refusals"] = json!([{
        "over": { "path": "fine", "input": "most" },
        "answer": [{ "text": { "en": "The fine is not within your limit" } }]
    }]);
}
