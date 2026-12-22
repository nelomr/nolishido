// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use regex_lite::Regex;

use super::{CatalogError, CatalogFault, InputKind, KindForm, MemberPointer};

/// The most characters of a pattern.
const LONGEST_PATTERN: usize = 512;

/// The most the largest numbers of all the counts of a pattern add up to.
const MOST_REPETITIONS: u32 = 256;

/// The pattern of a kind. It matches nothing until it is compiled.
#[derive(Debug)]
pub(crate) struct ValuePattern {
    text: String,
    compiled: Option<Regex>,
}

impl ValuePattern {
    /// The pattern written as `text`, not compiled yet.
    pub(crate) fn new(text: String) -> Self {
        Self {
            text,
            compiled: None,
        }
    }

    /// Whether the pattern matches the whole of `value`.
    pub(crate) fn matches(&self, value: &str) -> bool {
        self.compiled
            .as_ref()
            .is_some_and(|compiled| compiled.is_match(value))
    }

    /// Compiles the pattern, when its text is within the accepted syntax; says whether it did.
    fn compile(&mut self) -> bool {
        self.compiled = compiled(&self.text);
        self.compiled.is_some()
    }
}

/// Compiles the patterns of `kinds`.
///
/// # Errors
///
/// [`CatalogFault::Pattern`] at the pattern outside the accepted syntax or its limits.
pub(crate) fn compile_patterns(
    kinds: &mut BTreeMap<String, InputKind>,
) -> Result<(), CatalogError> {
    let kinds_at = MemberPointer::Catalog.member("kinds");
    for (id, kind) in kinds {
        if let KindForm::Pattern(pattern) = &mut kind.form
            && !pattern.compile()
        {
            return Err(CatalogError::at_pointer(
                CatalogFault::Pattern,
                &kinds_at.member(id).member("pattern"),
            ));
        }
    }
    Ok(())
}

/// The pattern `text` anchored to the whole value; nothing when it is refused. It is compiled alone
/// first, so a parenthesis of its own cannot close the group of the anchors.
fn compiled(text: &str) -> Option<Regex> {
    if !is_accepted_syntax(text) {
        return None;
    }
    Regex::new(text).ok()?;
    Regex::new(&format!("^(?:{text})$")).ok()
}

/// Whether `text` holds only what every host runs alike. The limits are on the text because a compiled
/// pattern takes a different size on each host. What this leaves open, such as a class or a count with
/// no end, does not compile.
fn is_accepted_syntax(text: &str) -> bool {
    (1..=LONGEST_PATTERN).contains(&text.len())
        && text.bytes().all(|byte| matches!(byte, b' '..=b'~'))
        && text
            .chars()
            .try_fold(PatternReader::START, PatternReader::step)
            .is_some()
}

/// A pattern read once from the left, one character at a time.
#[derive(Clone, Copy)]
struct PatternReader {
    position: Position,
    /// The largest numbers of the counts read so far, added up.
    repetitions: u32,
}

/// Where in a pattern the next character stands.
#[derive(Clone, Copy)]
enum Position {
    /// Outside a class; `countable` after what a count may follow: a character, an escape or a class.
    Outside { countable: bool },
    /// After a `(`, which opens only a group that captures nothing: the engine keeps memory for each
    /// group that does, and nothing reads it.
    GroupStart,
    /// After a `(?`.
    GroupMark,
    /// After a `[`, or after a `[^` when `negated`.
    ClassStart { negated: bool },
    /// Inside a class, past its first character.
    Class,
    /// Inside a class, after `\x`, `\u` or `\U`.
    ClassCode,
    /// After a backslash.
    Escape { in_class: bool },
    /// Inside the braces of a count.
    Count(Count),
}

/// The part of a count read so far.
#[derive(Clone, Copy)]
enum Count {
    /// `{`
    Opened,
    /// `{n`
    Lowest(u32),
    /// `{n,`
    Comma(u32),
    /// `{n,m`
    Highest(u32),
}

impl PatternReader {
    const START: Self = Self {
        position: Position::Outside { countable: false },
        repetitions: 0,
    };

    /// The reader past `character`; nothing when it is refused there.
    fn step(self, character: char) -> Option<Self> {
        let position = match self.position {
            Position::Count(count) if character == '}' => return self.close(count),
            Position::Count(count) => count.step(character).map(Position::Count),
            Position::Outside { countable } => outside(character, countable),
            Position::GroupStart => (character == '?').then_some(Position::GroupMark),
            Position::GroupMark => {
                (character == ':').then_some(Position::Outside { countable: false })
            }
            Position::ClassStart { negated } => class_start(character, negated),
            Position::Class => in_class(character),
            Position::ClassCode => in_class(character).filter(|_| character != '{'),
            Position::Escape { in_class } => Some(escape(character, in_class)),
        };
        position.map(|position| Self { position, ..self })
    }

    /// The reader past the end of `count`; nothing when it has no number or the counts add up to too
    /// much. A number too big for its type stays at the highest one, which is too much.
    fn close(self, count: Count) -> Option<Self> {
        let largest = match count {
            Count::Opened => return None,
            Count::Lowest(number) | Count::Comma(number) | Count::Highest(number) => number,
        };
        let repetitions = self.repetitions.saturating_add(largest);
        (repetitions <= MOST_REPETITIONS).then_some(Self {
            position: Position::Outside { countable: false },
            repetitions,
        })
    }
}

/// Past `character` outside a class.
fn outside(character: char, countable: bool) -> Option<Position> {
    match character {
        '\\' => Some(Position::Escape { in_class: false }),
        '[' => Some(Position::ClassStart { negated: false }),
        '(' => Some(Position::GroupStart),
        '{' => countable.then_some(Position::Count(Count::Opened)),
        '^' | '$' | '|' | ')' | '*' | '+' | '?' => Some(Position::Outside { countable: false }),
        _ => Some(Position::Outside { countable: true }),
    }
}

/// Past `character` at the start of a class, where a `]` could be read as its end or as a character.
fn class_start(character: char, negated: bool) -> Option<Position> {
    match character {
        '^' if !negated => Some(Position::ClassStart { negated: true }),
        ']' => None,
        _ => in_class(character),
    }
}

/// Past `character` inside a class.
fn in_class(character: char) -> Option<Position> {
    match character {
        '[' => None,
        ']' => Some(Position::Outside { countable: true }),
        '\\' => Some(Position::Escape { in_class: true }),
        _ => Some(Position::Class),
    }
}

/// Past `character` after a backslash. The code of a character takes no braces, which would read as
/// a count.
fn escape(character: char, in_class: bool) -> Position {
    let is_code = matches!(character, 'x' | 'u' | 'U');
    match (in_class, is_code) {
        (true, true) => Position::ClassCode,
        (true, false) => Position::Class,
        (false, _) => Position::Outside {
            countable: !is_code,
        },
    }
}

impl Count {
    /// The count past `character`: a digit, or the comma after the first number.
    fn step(self, character: char) -> Option<Self> {
        match (self, character.to_digit(10)) {
            (Self::Opened, Some(digit)) => Some(Self::Lowest(digit)),
            (Self::Lowest(number), Some(digit)) => Some(Self::Lowest(with_digit(number, digit))),
            (Self::Lowest(number), None) if character == ',' => Some(Self::Comma(number)),
            (Self::Comma(_), Some(digit)) => Some(Self::Highest(digit)),
            (Self::Highest(number), Some(digit)) => Some(Self::Highest(with_digit(number, digit))),
            _ => None,
        }
    }
}

fn with_digit(number: u32, digit: u32) -> u32 {
    number.saturating_mul(10).saturating_add(digit)
}
