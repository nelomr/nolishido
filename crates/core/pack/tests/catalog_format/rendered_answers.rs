// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The answers of the question type of the minimal catalog, once a scenario changed it, and how they are
//! compared: by their lines, or by the code of their refusal.

use std::collections::BTreeMap;
use std::error::Error;

use nolishido_pack::{Answer, AnswerRequest, Catalog, PreviewError, parse_catalog, render_answer};
use serde_json::Value;

use crate::built_requests::{Refusal, refusal_parts};
use crate::minimal_catalog::minimal_catalog_with;
use crate::seen_line::{SeenLine, seen_lines};

/// The input the question type of the minimal catalog requires, and a value it takes. It is given to every
/// answer rendered for its lines.
const REQUIRED_INPUT: (&str, &str) = ("branch", "central");

/// The lines of an answer, or the code of its refusal.
pub type Lines = Result<Vec<SeenLine>, &'static str>;

/// The minimal catalog changed by `edit`, parsed.
pub fn catalog_with(edit: impl FnOnce(&mut Value)) -> Result<Catalog, Box<dyn Error>> {
    let catalog = minimal_catalog_with(edit)?;
    Ok(parse_catalog(catalog.as_bytes())?)
}

/// The minimal catalog with `blocks` as the answer of its question type, parsed.
pub fn catalog_answering(blocks: Value) -> Result<Catalog, Box<dyn Error>> {
    catalog_with(|catalog| catalog["types"][0]["answer"] = blocks)
}

/// The lines of the answer in English to the JSON text `response`.
pub fn lines_of(catalog: &Catalog, response: &str) -> Lines {
    lines_of_type(catalog, "branch-hours", response)
}

/// As `lines_of`, for the question type `type_id`.
pub fn lines_of_type(catalog: &Catalog, type_id: &str, response: &str) -> Lines {
    rendered(catalog, type_id, "en", &[REQUIRED_INPUT], response)
        .map(|answer| seen_lines(answer.lines))
        .map_err(|error| error.code())
}

/// The language and the lines of the answer asked in `language`.
pub fn answer_in(
    catalog: &Catalog,
    language: &str,
    response: &str,
) -> Result<(String, Vec<SeenLine>), &'static str> {
    rendered(
        catalog,
        "branch-hours",
        language,
        &[REQUIRED_INPUT],
        response,
    )
    .map(|answer| (answer.language, seen_lines(answer.lines)))
    .map_err(|error| error.code())
}

/// Whether the answer in English is a refusal, and its lines, when `inputs` were given with the required
/// one.
pub fn answer_to_inputs(
    catalog: &Catalog,
    inputs: &[(&str, &str)],
    response: &str,
) -> Result<(bool, Vec<SeenLine>), &'static str> {
    let inputs = [inputs, &[REQUIRED_INPUT]].concat();
    rendered(catalog, "branch-hours", "en", &inputs, response)
        .map(|answer| (answer.refused, seen_lines(answer.lines)))
        .map_err(|error| error.code())
}

/// The refusal of the answer in English of the question type `type_id` when only `inputs` were given;
/// nothing when it is rendered.
pub fn refusal_of_answer(
    catalog: &Catalog,
    type_id: &str,
    inputs: &[(&str, &str)],
    response: &str,
) -> Option<Refusal> {
    rendered(catalog, type_id, "en", inputs, response)
        .err()
        .map(|error| refusal_parts(&error))
}

/// The inputs of a question type as they are given: the value of each, by its name.
pub fn given_inputs(inputs: &[(&str, &str)]) -> BTreeMap<String, String> {
    inputs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

fn rendered(
    catalog: &Catalog,
    type_id: &str,
    language: &str,
    inputs: &[(&str, &str)],
    response: &str,
) -> Result<Answer, PreviewError> {
    let request = AnswerRequest {
        type_id,
        language,
        inputs: &given_inputs(inputs),
        response: response.as_bytes(),
    };
    render_answer(catalog, &request)
}

/// The lines a scenario expects, each a text.
pub fn text_lines(texts: &[&str]) -> Vec<SeenLine> {
    texts
        .iter()
        .map(|text| SeenLine::Text((*text).to_owned()))
        .collect()
}
