// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;
use std::iter;

use super::value_text::template_parts;
use super::{
    AnswerBlock, Catalog, PreviewError, Template, TemplateValue, ValueFormat, answered_type,
};

/// The fields of a question type: the paths the values of its answer read, each once, in the order of
/// their placeholders in the first declared language.
///
/// # Errors
///
/// [`PreviewError`]: `Preview.UnknownType` when the catalog has no type `type_id`, and
/// `Preview.ListedOnly` when that type answers nothing.
pub fn answer_fields(catalog: &Catalog, type_id: &str) -> Result<Vec<String>, PreviewError> {
    let question_type = answered_type(catalog, type_id)?;
    let language = catalog.parts().languages.first().map_or("", String::as_str);
    let blocks = question_type.answer.iter().flatten();
    Ok(each_once(
        blocks.flat_map(|block| block_fields(block, language)),
    ))
}

/// The fields the values of `block` read, in order, as often as they are read.
fn block_fields(block: &AnswerBlock, language: &str) -> Vec<String> {
    let rows = block.rows.as_ref().map(|rows| rows.path.as_str());
    read_paths(&block.template, language)
        .into_iter()
        .map(|path| field_path(rows, path))
        .collect()
}

/// The paths the values of `template` read, in the order of their placeholders in `language`.
fn read_paths<'a>(template: &'a Template, language: &str) -> Vec<&'a str> {
    let text = template.text.get(language).map_or("", String::as_str);
    template_parts(text)
        .1
        .filter_map(|(name, _)| template.values.get(name))
        .flat_map(|value| value_paths(value, language))
        .collect()
}

/// The path of `value`, then its second path, then the paths of the values of its group.
fn value_paths<'a>(value: &'a TemplateValue, language: &str) -> Vec<&'a str> {
    let grouped = match &value.format {
        ValueFormat::Group(group) => read_paths(group, language),
        _ => Vec::new(),
    };
    iter::once(&value.path)
        .chain(&value.second_path)
        .map(String::as_str)
        .chain(grouped)
        .collect()
}

/// How `path` is written as a field, read in a row of the list at `rows` when there is one. `.` is
/// the value read from itself, and `[]` stands for the rows of a response that is the list.
pub(super) fn field_path(rows: Option<&str>, path: &str) -> String {
    match (rows, path) {
        (None, _) => path.to_owned(),
        (Some("."), ".") => "[]".to_owned(),
        (Some(rows), ".") => rows.to_owned(),
        (Some("."), member) => format!("[].{member}"),
        (Some(rows), member) => format!("{rows}[].{member}"),
    }
}

/// `fields` without repeats, each where it is first.
fn each_once(fields: impl Iterator<Item = String>) -> Vec<String> {
    let mut listed = BTreeSet::new();
    fields
        .filter(|field| listed.insert(field.clone()))
        .collect()
}
