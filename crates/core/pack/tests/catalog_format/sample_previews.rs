// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The sample catalog of a library and its expected previews, which `@nolishido/pack-sdk` compares
//! too: the native code gives the requests, the places of the faults and the verdicts on the patterns
//! that `tests/golden/sample_previews.json` records. Its answers are compared by the scenarios that
//! run on the sample.

use std::collections::BTreeMap;
use std::error::Error;

use nolishido_pack::{
    Answer, AnswerRequest, Catalog, PreviewError, RowsFrom, build_request, parse_catalog,
    render_answer,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::seen_line::SeenLine;
use crate::{refusal, refused};

/// The text of the sample catalog. The faults that give a line and a column count them here.
pub const SAMPLE_CATALOG: &str = include_str!("../golden/sample_catalog.json");

const SAMPLE_PREVIEWS: &str = include_str!("../golden/sample_previews.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SamplePreviews {
    pub answers: Vec<AnswerCase>,
    requests: Vec<RequestCase>,
    faults: Vec<FaultCase>,
    patterns: Vec<PatternCase>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerCase {
    #[serde(rename = "type")]
    pub type_id: String,
    pub language: String,
    pub inputs: BTreeMap<String, String>,
    pub response: String,
    pub refused: bool,
    lines: Vec<SampleLine>,
    pub fields: Vec<String>,
}

/// An entry of `lines`: a text, or the count of the rows left out.
#[derive(Deserialize)]
#[serde(untagged)]
enum SampleLine {
    Text(TextLine),
    RowsLeftOut(RowsLeftOutLine),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TextLine {
    text: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RowsLeftOutLine {
    shown: usize,
    total: usize,
    from: SampleEnd,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum SampleEnd {
    Start,
    End,
}

impl SampleLine {
    fn expected(&self) -> SeenLine {
        match self {
            Self::Text(line) => SeenLine::Text(line.text.clone()),
            Self::RowsLeftOut(entry) => SeenLine::RowsLeftOut {
                shown: entry.shown,
                total: entry.total,
                from: match entry.from {
                    SampleEnd::Start => RowsFrom::Start,
                    SampleEnd::End => RowsFrom::End,
                },
            },
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RequestCase {
    #[serde(rename = "type")]
    type_id: String,
    inputs: BTreeMap<String, String>,
    request: Option<String>,
    code: Option<String>,
    input: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FaultCase {
    find: String,
    replace: String,
    code: String,
    at: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PatternCase {
    pattern: String,
    code: Option<String>,
}

impl AnswerCase {
    /// The lines the case expects.
    pub fn lines(&self) -> Vec<SeenLine> {
        self.lines.iter().map(SampleLine::expected).collect()
    }

    /// The answer of `catalog` to the case, asked in `language`.
    pub fn rendered(&self, catalog: &Catalog, language: &str) -> Result<Answer, PreviewError> {
        let request = AnswerRequest {
            type_id: &self.type_id,
            language,
            inputs: &self.inputs,
            response: self.response.as_bytes(),
        };
        render_answer(catalog, &request)
    }
}

impl RequestCase {
    fn expected(&self) -> Result<String, (String, Option<String>)> {
        self.request
            .clone()
            .ok_or_else(|| (self.code.clone().unwrap_or_default(), self.input.clone()))
    }
}

/// The expected previews of the sample catalog.
pub fn sample_previews() -> Result<SamplePreviews, serde_json::Error> {
    serde_json::from_str(SAMPLE_PREVIEWS)
}

/// The sample catalog, parsed.
pub fn sample_catalog() -> Result<Catalog, Box<dyn Error>> {
    Ok(parse_catalog(SAMPLE_CATALOG.as_bytes())?)
}

/// The text of the sample catalog changed by `edit`.
pub fn sample_catalog_with(edit: impl FnOnce(&mut Value)) -> Result<String, serde_json::Error> {
    let mut catalog = serde_json::from_str(SAMPLE_CATALOG)?;
    edit(&mut catalog);
    Ok(catalog.to_string())
}

#[test]
fn sample_requests() {
    let catalog = sample_catalog().expect("the sample catalog is accepted");
    let cases = sample_previews().expect("the previews are read").requests;
    let name = |case: &RequestCase| format!("{} {:?}", case.type_id, case.inputs);

    let built: Vec<_> = cases
        .iter()
        .map(|case| {
            let request = build_request(&catalog, &case.type_id, &case.inputs)
                .map_err(|error| (error.code().to_owned(), error.input().map(str::to_owned)));
            (name(case), request)
        })
        .collect();
    let expected: Vec<_> = cases
        .iter()
        .map(|case| (name(case), case.expected()))
        .collect();

    assert_eq!(built, expected);
}

#[test]
fn sample_faults() {
    let cases = sample_previews().expect("the previews are read").faults;

    let found: Vec<_> = cases
        .iter()
        .map(|case| {
            let catalog = SAMPLE_CATALOG.replacen(&case.find, &case.replace, 1);
            (&case.replace, refusal(&catalog))
        })
        .collect();
    let expected: Vec<_> = cases
        .iter()
        .map(|case| (&case.replace, Some(refused(&case.code, &case.at))))
        .collect();

    assert_eq!(found, expected);
}

#[test]
fn sample_patterns() {
    let cases = sample_previews().expect("the previews are read").patterns;

    let found: Vec<_> = cases
        .iter()
        .map(|case| {
            let catalog = sample_catalog_with(|catalog| {
                let kind = &mut catalog["kinds"]["date"];
                kind["pattern"] = json!(case.pattern);
                if let Value::Object(members) = kind {
                    members.remove("example");
                }
            })
            .expect("the sample catalog is JSON");
            (&case.pattern, refusal(&catalog))
        })
        .collect();
    let expected: Vec<_> = cases
        .iter()
        .map(|case| {
            let verdict = case
                .code
                .as_deref()
                .map(|code| refused(code, "/kinds/date/pattern"));
            (&case.pattern, verdict)
        })
        .collect();

    assert_eq!(found, expected);
}
