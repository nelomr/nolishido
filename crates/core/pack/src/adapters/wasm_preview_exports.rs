// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The wasm exports of the previews: the answer and the request of a question type, from a catalog given
//! as bytes. `inputs` is a flat list, each name followed by its value.

use std::collections::BTreeMap;

use js_sys::Array;
use wasm_bindgen::prelude::*;

use super::catalog_json::parse_catalog;
use super::response_json::render_answer;
use super::wasm_exports::{answer, object};
use crate::domain::{
    Answer, AnswerLine, AnswerRequest, CatalogError, PreviewError, RowsFrom, answer_fields,
    build_request,
};

/// Renders the answer of the question type `type_id` in `language` from a response body: answers
/// `{ ok: { language, refused, lines, fields } }` or `{ error: code, at?, input? }`.
#[wasm_bindgen(js_name = previewAnswer)]
#[must_use]
pub fn preview_answer_export(
    catalog: &[u8],
    type_id: &str,
    language: &str,
    inputs: Vec<String>,
    response: &[u8],
) -> JsValue {
    let inputs = input_map(inputs);
    let request = AnswerRequest {
        type_id,
        language,
        inputs: &inputs,
        response,
    };
    answer_preview(catalog, &request).map_or_else(|refusal| refusal, |ok| answer("ok", ok))
}

/// Builds the request of the question type `type_id`: answers `{ ok: text }` or
/// `{ error: code, at?, input? }`.
#[wasm_bindgen(js_name = previewRequest)]
#[must_use]
pub fn preview_request_export(catalog: &[u8], type_id: &str, inputs: Vec<String>) -> JsValue {
    request_text(catalog, type_id, &input_map(inputs))
        .map_or_else(|refusal| refusal, |ok| answer("ok", JsValue::from_str(&ok)))
}

/// The preview of an answer, or the object of the first refusal. The request is built first, so that
/// the values of the inputs are judged before the response is read.
fn answer_preview(catalog: &[u8], request: &AnswerRequest<'_>) -> Result<JsValue, JsValue> {
    let catalog = parse_catalog(catalog).map_err(|error| catalog_refusal(&error))?;
    build_request(&catalog, request.type_id, request.inputs)
        .map_err(|error| preview_refusal(&error))?;
    let rendered = render_answer(&catalog, request).map_err(|error| preview_refusal(&error))?;
    let fields =
        answer_fields(&catalog, request.type_id).map_err(|error| preview_refusal(&error))?;
    Ok(preview(&rendered, &fields))
}

/// The text of a request, or the object of the first refusal.
fn request_text(
    catalog: &[u8],
    type_id: &str,
    inputs: &BTreeMap<String, String>,
) -> Result<String, JsValue> {
    let catalog = parse_catalog(catalog).map_err(|error| catalog_refusal(&error))?;
    build_request(&catalog, type_id, inputs).map_err(|error| preview_refusal(&error))
}

/// The value of each input by its name, from the flat list.
fn input_map(flat: Vec<String>) -> BTreeMap<String, String> {
    let mut inputs = BTreeMap::new();
    let mut flat = flat.into_iter();
    while let (Some(name), Some(value)) = (flat.next(), flat.next()) {
        inputs.insert(name, value);
    }
    inputs
}

/// `{ error, at }` of a refused catalog.
fn catalog_refusal(error: &CatalogError) -> JsValue {
    object(&[
        ("error", JsValue::from_str(error.code())),
        ("at", JsValue::from_str(&error.at())),
    ])
}

/// `{ error }` of a refused preview, with `input` when the refusal names one.
fn preview_refusal(error: &PreviewError) -> JsValue {
    let code = ("error", JsValue::from_str(error.code()));
    match error.input() {
        Some(input) => object(&[code, ("input", JsValue::from_str(input))]),
        None => object(&[code]),
    }
}

/// The plain object of an answer preview.
fn preview(rendered: &Answer, fields: &[String]) -> JsValue {
    let lines: Array = rendered.lines.iter().map(line).collect();
    let fields: Array = fields
        .iter()
        .map(|field| JsValue::from_str(field))
        .collect();
    object(&[
        ("language", JsValue::from_str(&rendered.language)),
        ("refused", JsValue::from_bool(rendered.refused)),
        ("lines", lines.into()),
        ("fields", fields.into()),
    ])
}

/// The plain object of one line of an answer.
fn line(line: &AnswerLine) -> JsValue {
    match line {
        AnswerLine::Text(text) => object(&[("text", JsValue::from_str(text))]),
        AnswerLine::RowsLeftOut { shown, total, from } => object(&[
            ("shown", JsValue::from(*shown)),
            ("total", JsValue::from(*total)),
            ("from", JsValue::from_str(end_word(*from))),
        ]),
    }
}

/// The word of the end of a list.
fn end_word(from: RowsFrom) -> &'static str {
    match from {
        RowsFrom::Start => "start",
        RowsFrom::End => "end",
    }
}
