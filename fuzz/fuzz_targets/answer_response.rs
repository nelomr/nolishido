// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The input is the body of a response to the question type `branch-loans` of the sample catalog, with
//! its inputs `branch` and `most` given. The pieces of each line of the answer must be its text, and the
//! readable text of the response must read as the values received.

#![no_main]

use std::collections::BTreeMap;
use std::iter::Peekable;
use std::str::Chars;
use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use nolishido_pack::{
    Answer, AnswerLine, AnswerRequest, Catalog, LinePiece, PreviewError, parse_catalog,
    readable_response, render_answer,
};

const SAMPLE_CATALOG: &[u8] =
    include_bytes!("../../crates/core/pack/tests/golden/sample_catalog.json");
const SEED: &[u8] = include_bytes!("../seeds/answer_response/valid");

/// The sample catalog, parsed once; ends the process when it is refused.
static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    let Ok(catalog) = parse_catalog(SAMPLE_CATALOG) else {
        eprintln!("answer_response: the sample catalog is refused");
        std::process::abort();
    };
    catalog
});

/// A value for each input; `most` is one that only some of the recorded balances are over.
static INPUTS: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    [("branch", "central"), ("most", "5.00")]
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .into()
});

fn call(input: &[u8]) -> Result<Answer, PreviewError> {
    let request = AnswerRequest::new("branch-loans", "en", &INPUTS, input);
    render_answer(&CATALOG, &request)
}

fn require_accepted_seed() {
    if call(SEED).is_err() || readable_response(SEED).is_err() {
        eprintln!("answer_response: the valid seed is refused");
        std::process::abort();
    }
}

/// Whether the pieces of `line`, joined, are its text; a line without text has none.
fn is_its_pieces(line: &AnswerLine) -> bool {
    let AnswerLine::Text { text, pieces, .. } = line else {
        return true;
    };
    let texts = pieces.iter().map(|piece| match piece {
        LinePiece::Words { text, .. } | LinePiece::Value { text, .. } => text.as_str(),
        _ => "",
    });
    texts.collect::<String>() == *text
}

/// A JSON value, read apart from the reader under test.
#[derive(Debug, PartialEq)]
enum Json {
    /// `null`, `true` or `false`.
    Word(String),
    Number(Number),
    Text(Vec<u16>),
    List(Vec<Json>),
    Object(BTreeMap<Vec<u16>, Json>),
}

/// A JSON number: the bits of its double, and its value when it is written as an integer of 64 bits.
#[derive(Debug)]
struct Number {
    double: u64,
    integer: Option<i128>,
}

impl PartialEq for Number {
    /// Two integers are the same digit by digit; any other two numbers, when they are the same double.
    fn eq(&self, other: &Self) -> bool {
        match (self.integer, other.integer) {
            (Some(one), Some(another)) => one == another,
            _ => self.double == other.double,
        }
    }
}

/// The value of `text`; nothing for one that cannot be read. It is only asked of a text that the reader
/// under test accepts, so it does not look for every fault.
fn json(text: &[u8]) -> Option<Json> {
    let mut characters = std::str::from_utf8(text).ok()?.chars().peekable();
    let value = read_value(&mut characters)?;
    skip_space(&mut characters);
    characters.next().is_none().then_some(value)
}

fn skip_space(characters: &mut Peekable<Chars<'_>>) {
    while characters.next_if(char::is_ascii_whitespace).is_some() {}
}

/// Whether the next character that is not a space is `expected`, which is then read.
fn is_next(characters: &mut Peekable<Chars<'_>>, expected: char) -> bool {
    skip_space(characters);
    characters.next_if_eq(&expected).is_some()
}

fn read_value(characters: &mut Peekable<Chars<'_>>) -> Option<Json> {
    if is_next(characters, '"') {
        return read_text(characters).map(Json::Text);
    }
    if is_next(characters, '[') {
        return read_list(characters).map(Json::List);
    }
    if is_next(characters, '{') {
        return read_object(characters).map(Json::Object);
    }
    let mut word = String::new();
    while let Some(character) =
        characters.next_if(|one| one.is_ascii_alphanumeric() || "+-.".contains(*one))
    {
        word.push(character);
    }
    if ["null", "true", "false"].contains(&word.as_str()) {
        return Some(Json::Word(word));
    }
    let integer = word
        .parse::<i64>()
        .map(i128::from)
        .or_else(|_| word.parse::<u64>().map(i128::from));
    Some(Json::Number(Number {
        double: word.parse::<f64>().ok()?.to_bits(),
        integer: integer.ok(),
    }))
}

fn read_list(characters: &mut Peekable<Chars<'_>>) -> Option<Vec<Json>> {
    let mut items = Vec::new();
    while !is_next(characters, ']') {
        items.push(read_value(characters)?);
        is_next(characters, ',');
    }
    Some(items)
}

fn read_object(characters: &mut Peekable<Chars<'_>>) -> Option<BTreeMap<Vec<u16>, Json>> {
    let mut members = BTreeMap::new();
    while !is_next(characters, '}') {
        let name = is_next(characters, '"').then(|| read_text(characters))??;
        is_next(characters, ':');
        members.insert(name, read_value(characters)?);
        is_next(characters, ',');
    }
    Some(members)
}

/// The UTF-16 units of a text whose first quotation mark is read, so that an escape is one unit.
fn read_text(characters: &mut Peekable<Chars<'_>>) -> Option<Vec<u16>> {
    let mut units = Vec::new();
    loop {
        match characters.next()? {
            '"' => return Some(units),
            '\\' => units.push(read_escape(characters)?),
            character => units.extend_from_slice(character.encode_utf16(&mut [0; 2])),
        }
    }
}

fn read_escape(characters: &mut Peekable<Chars<'_>>) -> Option<u16> {
    let escaped = match characters.next()? {
        'b' => '\u{8}',
        'f' => '\u{C}',
        'n' => '\n',
        'r' => '\r',
        't' => '\t',
        'u' => {
            let digits: String = characters.by_ref().take(4).collect();
            return u16::from_str_radix(&digits, 16).ok();
        }
        itself => itself,
    };
    u16::try_from(u32::from(escaped)).ok()
}

fuzz_target!(init: require_accepted_seed(), |data: &[u8]| {
    if let Ok(answer) = call(data) {
        assert!(answer.lines.iter().all(is_its_pieces), "the pieces are not the line");
    }
    if let Ok(text) = readable_response(data) {
        let received = json(data);
        assert!(received.is_some(), "the response cannot be read");
        assert!(json(text.as_bytes()) == received, "the values are not those received");
    }
});
