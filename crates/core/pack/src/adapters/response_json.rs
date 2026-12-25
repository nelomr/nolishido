// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The JSON of a response, mapped to the domain and rendered as an answer.

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{Error, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::number_object::{NextName, number_of};
use super::value_count::holds_more_values;
use crate::domain::{
    Answer, AnswerRequest, Catalog, MOST_VALUES, PreviewError, ResponseNumber, ResponseValue,
    answer_from, answered_type, readable_text, require_declared_names, require_given_inputs,
};

/// Renders the answer of a question type from one response: its values are copied as received, never
/// computed.
///
/// # Errors
///
/// [`PreviewError`] with the first fault, in this order: `Preview.UnknownType` when the catalog has no
/// such type; `Preview.ListedOnly` when the type answers nothing; `Input.Unknown` when a name given is
/// not one of its inputs; `Input.Missing` when a required one is not given; `Preview.Limit` when the
/// response holds too many values; `Preview.Response` when it cannot be read or repeats a name in an
/// object; and `Preview.Limit` when the answer prints too many values or bytes. The values of the inputs
/// are not judged.
pub fn render_answer(
    catalog: &Catalog,
    request: &AnswerRequest<'_>,
) -> Result<Answer, PreviewError> {
    let question_type = answered_type(catalog, request.type_id)?;
    require_declared_names(question_type, request.inputs)?;
    require_given_inputs(question_type, request.inputs)?;
    let response = read_response(request.response)?;
    answer_from(catalog, question_type, request, &response)
}

/// The JSON text `response` as people read it: a member or an item in each line, two spaces for each level,
/// the members of an object in the order of the bytes of their names, and each number as an answer prints
/// it. Nothing received can add a line or hide in one: a quotation mark, a backslash, a tab, a line feed and
/// what an answer escapes are JSON escapes, so the text reads back as the same values.
///
/// # Errors
///
/// [`PreviewError::Response`] and [`PreviewError::Limit`] for a response that [`render_answer`] refuses with
/// them, and [`PreviewError::Limit`] when the text passes 4,194,304 bytes.
pub fn readable_response(response: &[u8]) -> Result<String, PreviewError> {
    readable_text(&read_response(response)?)
}

/// The value of the JSON text `response`, whose values are only counted before any of them is built.
fn read_response(response: &[u8]) -> Result<ResponseValue, PreviewError> {
    let is_over_limit =
        holds_more_values(response, MOST_VALUES).map_err(|_| PreviewError::Response)?;
    if is_over_limit {
        return Err(PreviewError::Limit);
    }
    serde_json::from_slice(response).map_err(|_| PreviewError::Response)
}

impl<'de> Deserialize<'de> for ResponseValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ResponseValueVisitor)
    }
}

struct ResponseValueVisitor;

impl<'de> Visitor<'de> for ResponseValueVisitor {
    type Value = ResponseValue;

    #[mutants::skip] // only writes the text of serde's error, which render_answer discards via map_err(|_| ...); Visitor::expecting is required
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_unit<E: Error>(self) -> Result<ResponseValue, E> {
        Ok(ResponseValue::Null)
    }

    fn visit_bool<E: Error>(self, value: bool) -> Result<ResponseValue, E> {
        Ok(ResponseValue::Flag(value))
    }

    fn visit_u64<E: Error>(self, value: u64) -> Result<ResponseValue, E> {
        Ok(ResponseValue::Number(ResponseNumber::Unsigned(value)))
    }

    fn visit_i64<E: Error>(self, value: i64) -> Result<ResponseValue, E> {
        Ok(ResponseValue::Number(ResponseNumber::Signed(value)))
    }

    fn visit_f64<E: Error>(self, value: f64) -> Result<ResponseValue, E> {
        Ok(ResponseValue::Number(ResponseNumber::Double(value)))
    }

    fn visit_str<E: Error>(self, value: &str) -> Result<ResponseValue, E> {
        Ok(ResponseValue::Text(value.to_owned()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<ResponseValue, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = list.next_element()? {
            items.push(item);
        }
        Ok(ResponseValue::List(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut object: A) -> Result<ResponseValue, A::Error> {
        let mut members = BTreeMap::new();
        while let Some(name) = object.next_key()? {
            let NextName::Member(name) = name else {
                return number_of(object, self);
            };
            if members.insert(name, object.next_value()?).is_some() {
                return Err(A::Error::custom("a name is repeated in a JSON object"));
            }
        }
        Ok(ResponseValue::Object(members))
    }
}
