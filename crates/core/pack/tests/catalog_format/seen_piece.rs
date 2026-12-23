// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The pieces of the lines of an answer as the scenarios compare them: types of these tests, which they can
//! build.

use nolishido_pack::{
    Answer, AnswerLine, AnswerRequest, Catalog, LinePiece, ValueForm, render_answer,
};

use crate::rendered_answers::given_inputs;

/// A line of text of an answer, by its pieces.
#[derive(Debug, PartialEq, Eq)]
pub struct SeenLineOfText {
    pub text: String,
    pub pieces: Vec<SeenPiece>,
    pub is_row: bool,
}

/// A piece, by who wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeenPiece {
    Words(String),
    Value(SeenValue),
    /// Any other piece, as its `Debug` text. No scenario expects one, so it always fails the comparison.
    Other(String),
}

/// A piece of a value, with every member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeenValue {
    pub label: Option<String>,
    pub path: String,
    pub text: String,
    pub form: ValueForm,
}

impl From<LinePiece> for SeenPiece {
    fn from(piece: LinePiece) -> Self {
        match piece {
            LinePiece::Words { text, .. } => Self::Words(text),
            LinePiece::Value {
                label,
                path,
                text,
                form,
                ..
            } => Self::Value(SeenValue {
                label,
                path,
                text,
                form,
            }),
            other => Self::Other(format!("{other:?}")),
        }
    }
}

impl SeenPiece {
    /// The text of the piece.
    pub fn text(&self) -> &str {
        match self {
            Self::Words(text) | Self::Other(text) => text,
            Self::Value(value) => &value.text,
        }
    }

    /// Whether the piece is of words, with its text.
    fn author_and_text(self) -> (Author, String) {
        let author = match self {
            Self::Words(_) => Author::Pack,
            Self::Value(_) => Author::Response,
            Self::Other(_) => Author::Unknown,
        };
        (author, self.text().to_owned())
    }
}

/// Who a piece counts as written by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Author {
    Pack,
    Response,
    Unknown,
}

/// The lines of text of `answer`, with their pieces.
pub fn lines_of_text(answer: Answer) -> Vec<SeenLineOfText> {
    answer
        .lines
        .into_iter()
        .filter_map(|line| match line {
            AnswerLine::Text {
                text,
                pieces,
                is_row,
                ..
            } => Some(SeenLineOfText {
                text,
                pieces: pieces.into_iter().map(SeenPiece::from).collect(),
                is_row,
            }),
            _ => None,
        })
        .collect()
}

/// The lines of text of the answer of the question type of the minimal catalog to the JSON text
/// `response`, asked in `language`.
pub fn pieces_in(
    catalog: &Catalog,
    language: &str,
    response: &str,
) -> Result<Vec<SeenLineOfText>, &'static str> {
    let inputs = given_inputs(&[("branch", "central")]);
    let request = AnswerRequest::new("branch-hours", language, &inputs, response.as_bytes());
    render_answer(catalog, &request)
        .map(lines_of_text)
        .map_err(|error| error.code())
}

/// Each line of the answer in English, as the author and the text of each of its pieces.
pub fn authors_and_texts(
    catalog: &Catalog,
    response: &str,
) -> Result<Vec<Vec<(Author, String)>>, &'static str> {
    let lines = pieces_in(catalog, "en", response)?;
    Ok(lines
        .into_iter()
        .map(|line| {
            let pieces = line.pieces.into_iter();
            pieces.map(SeenPiece::author_and_text).collect()
        })
        .collect())
}

/// The values of all the lines of the answer in `language`, in order.
pub fn values_in(
    catalog: &Catalog,
    language: &str,
    response: &str,
) -> Result<Vec<SeenValue>, &'static str> {
    let lines = pieces_in(catalog, language, response)?;
    Ok(lines
        .into_iter()
        .flat_map(|line| line.pieces)
        .filter_map(|piece| match piece {
            SeenPiece::Value(value) => Some(value),
            _ => None,
        })
        .collect())
}

/// The piece of words that a scenario expects.
pub fn words(text: &str) -> (Author, String) {
    (Author::Pack, text.to_owned())
}

/// The piece of a value that a scenario expects.
pub fn value(text: &str) -> (Author, String) {
    (Author::Response, text.to_owned())
}
