// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The answers of the question type of the minimal catalog, once a scenario changed it, and how they are
//! compared: by their lines, or by the code of their refusal.

use std::collections::BTreeMap;
use std::error::Error;

use nolishido_pack::{Answer, AnswerLine, AnswerRequest, Catalog, parse_catalog, render_answer};
use serde_json::Value;

use crate::minimal_catalog::minimal_catalog_with;

/// The lines of an answer, or the code of its refusal.
pub type Lines = Result<Vec<AnswerLine>, &'static str>;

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
    rendered(catalog, type_id, "en", &[], response).map(|answer| answer.lines)
}

/// The language and the lines of the answer asked in `language`.
pub fn answer_in(
    catalog: &Catalog,
    language: &str,
    response: &str,
) -> Result<(String, Vec<AnswerLine>), &'static str> {
    rendered(catalog, "branch-hours", language, &[], response)
        .map(|answer| (answer.language, answer.lines))
}

/// Whether the answer in English is a refusal, and its lines, when `inputs` were given.
pub fn answer_to_inputs(
    catalog: &Catalog,
    inputs: &[(&str, &str)],
    response: &str,
) -> Result<(bool, Vec<AnswerLine>), &'static str> {
    rendered(catalog, "branch-hours", "en", inputs, response)
        .map(|answer| (answer.refused, answer.lines))
}

fn rendered(
    catalog: &Catalog,
    type_id: &str,
    language: &str,
    inputs: &[(&str, &str)],
    response: &str,
) -> Result<Answer, &'static str> {
    let inputs: BTreeMap<String, String> = inputs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    let request = AnswerRequest {
        type_id,
        language,
        inputs: &inputs,
        response: response.as_bytes(),
    };
    render_answer(catalog, &request).map_err(|error| error.code())
}

/// The lines a scenario expects, each a text.
pub fn text_lines(texts: &[&str]) -> Vec<AnswerLine> {
    texts
        .iter()
        .map(|text| AnswerLine::Text((*text).to_owned()))
        .collect()
}
