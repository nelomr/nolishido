// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use regex_lite::{Regex, RegexBuilder};

use super::{CatalogError, CatalogFault, InputKind, KindForm, MemberPointer};

/// The most characters of a pattern.
const LONGEST_PATTERN: usize = 512;

/// The most the largest numbers of all the counts of a pattern add up to.
const MOST_REPETITIONS: u32 = 256;

/// The most groups of a pattern one inside another.
const MOST_NESTED_GROUPS: u32 = 32;

/// The highest ASCII character.
const LAST_ASCII_CHARACTER: u32 = 0x7F;

/// The most levels the engine reads: what [`MOST_NESTED_GROUPS`] groups need when each is repeated and
/// holds an alternation of several things in a row. It is given, so a change of the engine's own limit
/// changes no verdict.
const MOST_ENGINE_LEVELS: u32 = 100;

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

    /// This pattern anchored to the whole value, with the case of ASCII letters ignored; nothing when it
    /// does not compile. It has as many levels as the one that is compiled to match a value, since the
    /// engine limits them.
    pub(crate) fn in_any_case(&self) -> Option<Regex> {
        engine_pattern(&format!("^(?i:{})$", self.text))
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
    engine_pattern(text)?;
    engine_pattern(&format!("^(?:{text})$"))
}

/// The pattern `text` as the engine runs it; nothing when it does not compile.
fn engine_pattern(text: &str) -> Option<Regex> {
    RegexBuilder::new(text)
        .nest_limit(MOST_ENGINE_LEVELS)
        .build()
        .ok()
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
    /// The groups that are open.
    open_groups: u32,
    /// The largest numbers of the counts read so far, added up.
    repetitions: u32,
}

/// Where in a pattern the next character stands.
#[derive(Clone, Copy)]
enum Position {
    /// Outside a class, after `last`.
    Outside { last: Last },
    /// After a `(`, which opens only a group that captures nothing: the engine keeps memory for each
    /// group that does, and nothing reads it.
    GroupStart,
    /// After a `(?`.
    GroupMark,
    /// After a `[`, or after a `[^` when `negated`.
    ClassStart { negated: bool },
    /// Inside a class, past its first character.
    Class,
    /// After a backslash.
    Escape { in_class: bool },
    /// After a `\x`, a `\u` or a `\U`, before the last digit.
    Code(CharacterCode),
    /// Inside the braces of a count.
    Count(Count),
}

/// What a repetition would follow.
#[derive(Clone, Copy)]
enum Last {
    /// A character, an escape or a class: any repetition may follow it.
    Item,
    /// A `*`, a `+`, a `?` or a count: no repetition may follow it.
    Repetition,
    /// Anything else, or nothing: no count may follow it.
    Other,
}

/// The part read so far of the code of a character.
#[derive(Clone, Copy)]
struct CharacterCode {
    in_class: bool,
    digits_left: u32,
    number: u32,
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
        position: Position::Outside { last: Last::Other },
        open_groups: 0,
        repetitions: 0,
    };

    /// The reader past `character`; nothing when it is refused there.
    fn step(self, character: char) -> Option<Self> {
        let position = match self.position {
            Position::Count(count) if character == '}' => return self.close(count),
            Position::Count(count) => count.step(character).map(Position::Count),
            Position::Outside { last } => return self.outside(character, last),
            Position::GroupStart => (character == '?').then_some(Position::GroupMark),
            Position::GroupMark => {
                (character == ':').then_some(Position::Outside { last: Last::Other })
            }
            Position::ClassStart { negated } => class_start(character, negated),
            Position::Class => in_class(character),
            Position::Code(code) => code.step(character),
            Position::Escape { in_class } => Some(escape(character, in_class)),
        };
        position.map(|position| Self { position, ..self })
    }

    /// The reader past `character` outside a class, after `last`; nothing when it is refused there, when it
    /// opens too many groups one inside another or when it closes none.
    fn outside(self, character: char, last: Last) -> Option<Self> {
        let open_groups = match character {
            '(' => self.open_groups + 1,
            ')' => self.open_groups.checked_sub(1)?,
            _ => self.open_groups,
        };
        let position = outside(character, last)?;
        (open_groups <= MOST_NESTED_GROUPS).then_some(Self {
            position,
            open_groups,
            ..self
        })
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
            position: Position::Outside {
                last: Last::Repetition,
            },
            repetitions,
            ..self
        })
    }
}

/// Past `character` outside a class, after `last`.
fn outside(character: char, last: Last) -> Option<Position> {
    let last = match (character, last) {
        ('\\', _) => return Some(Position::Escape { in_class: false }),
        ('[', _) => return Some(Position::ClassStart { negated: false }),
        ('(', _) => return Some(Position::GroupStart),
        ('{', Last::Item) => return Some(Position::Count(Count::Opened)),
        ('{', _) | ('*' | '+' | '?', Last::Repetition) => return None,
        ('*' | '+' | '?', _) => Last::Repetition,
        ('^' | '$' | '|' | ')', _) => Last::Other,
        _ => Last::Item,
    };
    Some(Position::Outside { last })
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
        ']' => Some(Position::Outside { last: Last::Item }),
        '\\' => Some(Position::Escape { in_class: true }),
        _ => Some(Position::Class),
    }
}

/// Past `character` after a backslash.
fn escape(character: char, in_class: bool) -> Position {
    let digits_left = match character {
        'x' => 2,
        'u' => 4,
        'U' => 8,
        _ => return past_escape(in_class),
    };
    Position::Code(CharacterCode {
        in_class,
        digits_left,
        number: 0,
    })
}

/// Past the end of an escape.
fn past_escape(in_class: bool) -> Position {
    if in_class {
        Position::Class
    } else {
        Position::Outside { last: Last::Item }
    }
}

impl CharacterCode {
    /// Past `character`, the next digit of the code; nothing when it is no hexadecimal digit, or when it is
    /// the last one and the code is that of an ASCII character, which is written as it is: with the case
    /// ignored, the engine refuses a range that ends in the code of a letter.
    fn step(self, character: char) -> Option<Position> {
        let number = self.number * 16 + character.to_digit(16)?;
        if self.digits_left > 1 {
            return Some(Position::Code(Self {
                digits_left: self.digits_left - 1,
                number,
                ..self
            }));
        }
        (number > LAST_ASCII_CHARACTER).then(|| past_escape(self.in_class))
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
