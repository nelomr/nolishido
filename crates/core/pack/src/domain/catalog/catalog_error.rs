// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::text_check::is_safe_text;

/// Why a catalog was refused: its first fault and the place of that fault. It holds no other content
/// of the catalog.
#[derive(Debug, thiserror::Error)]
#[error("{} at {}", self.code(), self.at())]
pub struct CatalogError {
    fault: CatalogFault,
    place: CatalogPlace,
}

impl CatalogError {
    /// The refusal of a catalog that cannot be read as the format past `line` and `column`.
    pub(crate) fn unreadable(line: usize, column: usize) -> Self {
        Self {
            fault: CatalogFault::Shape,
            place: CatalogPlace::Position { line, column },
        }
    }

    /// The refusal for `fault` in the member at `at`.
    pub(crate) fn at_pointer(fault: CatalogFault, at: &MemberPointer<'_>) -> Self {
        Self {
            fault,
            place: CatalogPlace::Pointer(at.text()),
        }
    }

    /// The stable code of this refusal: `Catalog.` followed by the name of its fault.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self.fault {
            CatalogFault::UnknownSchema => "Catalog.UnknownSchema",
            CatalogFault::Shape => "Catalog.Shape",
            CatalogFault::Language => "Catalog.Language",
            CatalogFault::Text => "Catalog.Text",
            CatalogFault::Placeholder => "Catalog.Placeholder",
            CatalogFault::Id => "Catalog.Id",
            CatalogFault::Reference => "Catalog.Reference",
            CatalogFault::Pattern => "Catalog.Pattern",
            CatalogFault::Kind => "Catalog.Kind",
            CatalogFault::Route => "Catalog.Route",
            CatalogFault::Answer => "Catalog.Answer",
            CatalogFault::Input => "Catalog.Input",
            CatalogFault::Limit => "Catalog.Limit",
        }
    }

    /// The place of the fault, as text for the author of the catalog: a line and column, or the JSON
    /// Pointer (RFC 6901) of the member.
    #[must_use]
    pub fn at(&self) -> String {
        match &self.place {
            CatalogPlace::Position { line, column } => format!("line {line}, column {column}"),
            CatalogPlace::Pointer(pointer) => pointer.clone(),
        }
    }
}

/// The rule a refused catalog breaks.
#[derive(Debug)]
pub(crate) enum CatalogFault {
    /// `catalog_schema` is an integer this build does not know.
    UnknownSchema,
    /// The catalog is not JSON, or a member is unknown, missing, repeated, misplaced, of another type
    /// or out of its range.
    Shape,
    /// The declared languages are not a list of distinct tags, or a text does not hold exactly them.
    Language,
    /// A text is empty, too long or holds a character that is not allowed, or is a keyword, an example
    /// question, a word of a reading aid, a label of a value, a text of an input left out or a help with no
    /// letter, or the name of a unit that does not begin with a letter or that ends with a space.
    Text,
    /// The placeholders of a template differ from the names of its values.
    Placeholder,
    /// An id or a name is malformed or repeated.
    Id,
    /// A member names something the catalog does not declare, or a fixed word is missing.
    Reference,
    /// A pattern is outside the accepted syntax or its limits.
    Pattern,
    /// A kind disagrees with its own range, choices, example or aliases.
    Kind,
    /// A route is not safe, or its placeholders are not the path inputs.
    Route,
    /// A question type is neither answered nor listed only.
    Answer,
    /// An input is not used, is used where it has no meaning, or counts one that it cannot count; or a name
    /// of an order is out of place, or is of an input that the order never fills.
    Input,
    /// A list, a map, the texts to match with patterns, the values of the catalog, or its keywords, words
    /// of the reading aids and alias names together exceed their limit.
    Limit,
}

/// Where a catalog breaks a rule.
#[derive(Debug)]
enum CatalogPlace {
    /// The line and column the reader stopped at.
    Position { line: usize, column: usize },
    /// The JSON Pointer of the faulty member.
    Pointer(String),
}

/// The way to a member of a catalog, step by step from the whole catalog. Its text is made only for a
/// refusal.
#[derive(Clone, Copy)]
pub(crate) enum MemberPointer<'a> {
    /// The whole catalog.
    Catalog,
    /// A member of an object, by its name.
    Member(&'a MemberPointer<'a>, &'a str),
    /// An entry of a list, by its index.
    Entry(&'a MemberPointer<'a>, usize),
}

impl MemberPointer<'_> {
    /// The member `name` of the object here.
    pub(crate) fn member<'b>(&'b self, name: &'b str) -> MemberPointer<'b> {
        MemberPointer::Member(self, name)
    }

    /// The entry `index` of the list here.
    pub(crate) fn entry(&self, index: usize) -> MemberPointer<'_> {
        MemberPointer::Entry(self, index)
    }

    /// The JSON Pointer of this member. It ends at the object that holds the first name that is not
    /// safe to show.
    fn text(&self) -> String {
        let mut text = String::new();
        self.write_to(&mut text);
        text
    }

    /// Writes the steps of this pointer to `text` and says whether it wrote all of them.
    fn write_to(&self, text: &mut String) -> bool {
        match self {
            Self::Catalog => true,
            Self::Member(holder, name) => holder.write_to(text) && write_name(text, name),
            Self::Entry(holder, index) => {
                holder.write_to(text) && write_name(text, &index.to_string())
            }
        }
    }
}

/// Adds `name` to the pointer `text`, escaped, when it is safe to show; says whether it did.
fn write_name(text: &mut String, name: &str) -> bool {
    let is_safe = is_safe_text(name);
    if is_safe {
        text.push('/');
        text.push_str(&name.replace('~', "~0").replace('/', "~1"));
    }
    is_safe
}
