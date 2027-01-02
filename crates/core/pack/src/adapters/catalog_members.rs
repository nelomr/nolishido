// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The members of a catalog DTO, checked one by one and mapped to the domain: which members each schema,
//! kind and value format takes, their ranges, the lists that cannot be empty and the paths.
//!
//! A member that no rule reads later is checked here and dropped.

use std::collections::BTreeMap;

use nolishido_trust::JsonObject;

use super::catalog_json::{
    BlockDto, CatalogDto, InputDto, KindDto, LanguageTextDto, LanguageTextsDto, ProfileDto,
    RuleDto, ScopeDto, SendDto, TypeDto, UnitDto, ValueDto,
};
use super::later_members::{LaterMembers, later_members};
use super::unique_name_map::UniqueNameMap;
use crate::domain::{
    AmountUnit, AnswerBlock, BlockRows, CatalogError, CatalogFault, CatalogParts, ChoiceValues,
    InputKind, KindForm, LanguageText, LanguageTexts, MemberPointer, Mode, NameTable, Profile,
    QuestionType, RefusalRule, RequestPart, RowsFrom, Scope, Template, TemplateValue, Topic,
    TypeInput, ValueFormat, ValuePattern, ValueSplit, WireParameter,
};

/// The highest `min` and `max` of an integer kind: the last integer every JSON reader keeps exact.
const HIGHEST_INTEGER: u64 = 9_007_199_254_740_991;

/// The most values an input can take.
const MOST_ITEMS: u64 = 1_000;

/// The fewest inputs whose values an order tells apart.
const FEWEST_BY_ORDER: usize = 2;

/// The most characters of a path.
const LONGEST_PATH: usize = 512;

/// The most characters of a member name in a path.
const LONGEST_PATH_NAME: usize = 64;

type Checked<T> = Result<T, CatalogError>;

/// The parts of the catalog `dto`.
///
/// # Errors
///
/// [`CatalogFault::Shape`] at the first member that has no meaning where it stands, is missing or is
/// out of its range.
pub(super) fn catalog_parts(dto: CatalogDto) -> Checked<CatalogParts> {
    let root = MemberPointer::Catalog;
    let later = later_members(dto.catalog_schema);
    Ok(CatalogParts {
        languages: dto.languages,
        words: language_text_map(dto.words),
        tables: dto
            .tables
            .map_or_else(BTreeMap::new, |tables| values_of(tables, language_text_map)),
        kinds: map_of(&root.member("kinds"), dto.kinds, |at, dto| {
            kind(at, dto, later)
        })?,
        scopes: optional_list(&root.member("scopes"), dto.scopes, scope)?,
        topics: filled_list(&root.member("topics"), dto.topics, |_, topic| {
            Ok(Topic {
                id: topic.id,
                title: language_text(topic.title),
            })
        })?,
        profiles: filled_list(&root.member("profiles"), dto.profiles, profile)?,
        types: filled_list(&root.member("types"), dto.types, |at, dto| {
            question_type(at, dto, later)
        })?,
    })
}

fn scope(at: &MemberPointer<'_>, dto: ScopeDto) -> Checked<Scope> {
    Ok(Scope {
        id: dto.id,
        title: language_text(dto.title),
        keywords: language_texts(&at.member("keywords"), dto.keywords)?,
    })
}

fn profile(at: &MemberPointer<'_>, dto: ProfileDto) -> Checked<Profile> {
    let default_mode =
        Mode::from_name(&dto.default_mode).ok_or_else(|| shape(&at.member("default_mode")))?;
    Ok(Profile {
        id: dto.id,
        title: language_text(dto.title),
        description: language_text(dto.description),
        default_mode,
    })
}

/// A kind that takes the members `later` of those that only some schemas have.
fn kind(at: &MemberPointer<'_>, dto: KindDto, later: &LaterMembers) -> Checked<InputKind> {
    require_own_members(at, &[("help", dto.help.is_some())], later.kind)?;
    let given = [
        ("pattern", dto.pattern.is_some()),
        ("values", dto.values.is_some()),
        ("min", dto.min.is_some()),
        ("max", dto.max.is_some()),
        ("aliases", dto.aliases.is_some()),
    ];
    let (form, own_members): (_, &[&str]) = match dto.form.as_str() {
        "pattern" => {
            let pattern = given_member(at, "pattern", dto.pattern)?;
            (
                KindForm::Pattern(ValuePattern::new(pattern)),
                &["pattern", "aliases"],
            )
        }
        "choice" => {
            let values = given_member(at, "values", dto.values)?;
            require(!values.is_empty(), &at.member("values"))?;
            (
                KindForm::Choice(ChoiceValues::new(values)),
                &["values", "aliases"],
            )
        }
        "integer" => {
            let min = given_bound(at, "min", dto.min)?;
            let max = given_bound(at, "max", dto.max)?;
            (KindForm::Integer { min, max }, &["min", "max"])
        }
        "decimal" => (KindForm::Decimal, &[]),
        _ => return Err(shape(&at.member("is"))),
    };
    require_own_members(at, &given, own_members)?;
    Ok(InputKind {
        form,
        hint: language_text(dto.hint),
        help: dto.help.map(language_text),
        example: dto.example,
        aliases: dto
            .aliases
            .map_or_else(BTreeMap::new, UniqueNameMap::into_map),
        ready_aliases: BTreeMap::new(),
        takes_numbers: false,
    })
}

/// A bound of an integer kind.
fn given_bound(at: &MemberPointer<'_>, name: &str, bound: Option<u64>) -> Checked<u64> {
    let bound = given_member(at, name, bound)?;
    require(bound <= HIGHEST_INTEGER, &at.member(name))?;
    Ok(bound)
}

/// A question type that takes, with its inputs and values, the members `later` of those that only some
/// schemas have.
fn question_type(
    at: &MemberPointer<'_>,
    dto: TypeDto,
    later: &LaterMembers,
) -> Checked<QuestionType> {
    let given = [("by_order", dto.by_order.is_some())];
    require_own_members(at, &given, later.question_type)?;
    require(
        dto.by_order
            .as_ref()
            .is_none_or(|names| names.len() >= FEWEST_BY_ORDER),
        &at.member("by_order"),
    )?;
    require(!dto.profiles.is_empty(), &at.member("profiles"))?;
    Ok(QuestionType {
        id: dto.id,
        topic: dto.topic,
        scope: dto.scope,
        profiles: dto.profiles,
        title: language_text(dto.title),
        examples: language_texts(&at.member("examples"), dto.examples)?,
        keywords: language_texts(&at.member("keywords"), dto.keywords)?,
        inputs: list_of(&at.member("inputs"), dto.inputs, |at, dto| {
            type_input(at, dto, later)
        })?,
        by_order: dto.by_order.unwrap_or_default(),
        routes: dto.routes,
        listed_only: dto.listed_only.unwrap_or_default(),
        answer: dto
            .answer
            .map(|blocks| {
                list_of(&at.member("answer"), blocks, |at, dto| {
                    answer_block(at, dto, later)
                })
            })
            .transpose()?,
        refusals: optional_list(&at.member("refusals"), dto.refusals, |at, dto| {
            refusal_rule(at, dto, later)
        })?,
    })
}

fn type_input(at: &MemberPointer<'_>, dto: InputDto, later: &LaterMembers) -> Checked<TypeInput> {
    require(
        dto.max_items
            .is_none_or(|items| (1..=MOST_ITEMS).contains(&items)),
        &at.member("max_items"),
    )?;
    let given = [
        ("marks", dto.marks.is_some()),
        ("only_marked", dto.only_marked.is_some()),
        ("not_beside", dto.not_beside.is_some()),
        ("when_left_out", dto.when_left_out.is_some()),
        ("counts", dto.counts.is_some()),
        ("help", dto.help.is_some()),
        ("units", dto.units.is_some()),
    ];
    require_own_members(at, &given, later.input)?;
    require(
        dto.when_left_out.is_none() || !dto.required,
        &at.member("when_left_out"),
    )?;
    let units_at = at.member("units");
    require(dto.units.is_none() || dto.counts.is_some(), &units_at)?;
    let send_at = at.member("send");
    Ok(TypeInput {
        name: dto.name,
        kind: dto.kind,
        required: dto.required,
        description: language_text(dto.description),
        send: dto
            .send
            .map(|JsonObject(send)| wire_parameter(&send_at, send))
            .transpose()?,
        max_items: dto.max_items,
        marks: aid_words(&at.member("marks"), dto.marks)?,
        only_marked: dto.only_marked.unwrap_or_default(),
        not_beside: aid_words(&at.member("not_beside"), dto.not_beside)?,
        when_left_out: dto.when_left_out.map(language_text),
        counts: dto.counts,
        help: dto.help.map(language_text),
        units: amount_units(&units_at, dto.units)?,
    })
}

/// The units of an amount, which can be left out. Only the last one may be for whatever is counted: no value
/// would reach those after it.
fn amount_units(
    at: &MemberPointer<'_>,
    dtos: Option<Vec<JsonObject<UnitDto>>>,
) -> Checked<Vec<AmountUnit>> {
    let units = optional_list(at, dtos, |_, unit| {
        Ok(AmountUnit {
            of: unit.of,
            name: language_text(unit.name),
        })
    })?;
    if let Some((_, before_the_last)) = units.split_last() {
        before_the_last
            .iter()
            .enumerate()
            .try_for_each(|(index, unit)| require(unit.of.is_some(), &at.entry(index)))?;
    }
    Ok(units)
}

/// The words of a reading aid that can be left out. A language may have none, but not all of them; an aid
/// with no language at all is left to the check of the languages.
fn aid_words(
    at: &MemberPointer<'_>,
    dto: Option<LanguageTextsDto>,
) -> Checked<Option<LanguageTexts>> {
    let words = dto.map(UniqueNameMap::into_map);
    require(
        words
            .as_ref()
            .is_none_or(|words| words.is_empty() || words.values().any(|words| !words.is_empty())),
        at,
    )?;
    Ok(words)
}

fn wire_parameter(at: &MemberPointer<'_>, dto: SendDto) -> Checked<WireParameter> {
    let part = match dto.part.as_str() {
        "path" => RequestPart::Path,
        "query" => RequestPart::Query,
        _ => return Err(shape(&at.member("in"))),
    };
    let split = match dto.split {
        Some(JsonObject(split)) => {
            require(
                is_one_printable_character(&split.at),
                &at.member("split").member("at"),
            )?;
            Some(ValueSplit {
                at: split.at,
                rest: split.rest,
            })
        }
        None => None,
    };
    Ok(WireParameter {
        part,
        name: dto.name,
        split,
    })
}

fn refusal_rule(
    at: &MemberPointer<'_>,
    dto: RuleDto,
    later: &LaterMembers,
) -> Checked<RefusalRule> {
    let JsonObject(over) = dto.over;
    require_path(Some(&over.path), &at.member("over").member("path"))?;
    Ok(RefusalRule {
        path: over.path,
        input: over.input,
        answer: filled_list(&at.member("answer"), dto.answer, |at, dto| {
            answer_block(at, dto, later)
        })?,
    })
}

fn answer_block(
    at: &MemberPointer<'_>,
    dto: BlockDto,
    later: &LaterMembers,
) -> Checked<AnswerBlock> {
    require_path(dto.if_present.as_ref(), &at.member("if_present"))?;
    require_path(dto.rows.as_ref(), &at.member("rows"))?;
    let given = [
        ("from", dto.from.is_some()),
        ("unavailable", dto.unavailable.is_some()),
    ];
    let own_members: &[&str] = if dto.rows.is_some() {
        &["from", "unavailable"]
    } else {
        &[]
    };
    require_own_members(at, &given, own_members)?;
    let from = rows_from(dto.from.as_deref(), &at.member("from"))?;
    let unavailable = dto.unavailable.map(language_text);
    Ok(AnswerBlock {
        if_present: dto.if_present,
        rows: dto.rows.map(|path| BlockRows {
            path,
            from,
            unavailable,
        }),
        template: Template {
            text: language_text(dto.text),
            values: match dto.values {
                Some(values) => map_of(&at.member("values"), values, |at, dto| {
                    block_value(at, dto, later)
                })?,
                None => BTreeMap::new(),
            },
        },
    })
}

/// The end that rows are counted from: the start when it is left out.
fn rows_from(from: Option<&str>, at: &MemberPointer<'_>) -> Checked<RowsFrom> {
    match from {
        None | Some("start") => Ok(RowsFrom::Start),
        Some("end") => Ok(RowsFrom::End),
        Some(_) => Err(shape(at)),
    }
}

/// A value of a block, which may be a group.
fn block_value(
    at: &MemberPointer<'_>,
    dto: ValueDto,
    later: &LaterMembers,
) -> Checked<TemplateValue> {
    require_own_members(at, &label_member(&dto), later.block_value)?;
    if dto.format == "group" {
        group(at, dto)
    } else {
        single_value(at, dto)
    }
}

/// A value that is a template of its own, whose values are single ones.
fn group(at: &MemberPointer<'_>, dto: ValueDto) -> Checked<TemplateValue> {
    require_read_members(at, &dto)?;
    require_own_members(at, &format_members(&dto), &["text", "values"])?;
    let text = given_member(at, "text", dto.text)?;
    let values = given_member(at, "values", dto.values)?;
    Ok(TemplateValue {
        path: dto.path,
        second_path: dto.second_path,
        null_word: dto.null_word,
        format: ValueFormat::Group(Template {
            text: language_text(text),
            values: map_of(&at.member("values"), values, group_value)?,
        }),
        label: dto.label.map(language_text),
    })
}

/// A value inside a group: a single one, with no label of its own.
fn group_value(at: &MemberPointer<'_>, dto: ValueDto) -> Checked<TemplateValue> {
    require_own_members(at, &label_member(&dto), &[])?;
    single_value(at, dto)
}

/// A value of any format but a group.
fn single_value(at: &MemberPointer<'_>, dto: ValueDto) -> Checked<TemplateValue> {
    require_read_members(at, &dto)?;
    let given = format_members(&dto);
    let (format, own_members): (_, &[&str]) = match dto.format.as_str() {
        "text" => (ValueFormat::Text { unit: dto.unit }, &["unit"]),
        "flag" => (ValueFormat::Flag, &[]),
        "words" => (ValueFormat::Words { table: dto.table }, &["table"]),
        "name" => {
            let id = given_member(at, "table", dto.table)?;
            let before = dto.before;
            (
                ValueFormat::Name(NameTable { id, before }),
                &["table", "before"],
            )
        }
        "list" if dto.table.is_none() => (ValueFormat::List(None), &[]),
        "list" => {
            let before = dto.before;
            let table = dto.table.map(|id| NameTable { id, before });
            (ValueFormat::List(table), &["table", "before"])
        }
        _ => return Err(shape(&at.member("as"))),
    };
    require_own_members(at, &given, own_members)?;
    Ok(TemplateValue {
        path: dto.path,
        second_path: dto.second_path,
        null_word: dto.null_word,
        format,
        label: dto.label.map(language_text),
    })
}

/// The label, and whether `dto` holds it. Where the value stands says whether it takes one.
fn label_member(dto: &ValueDto) -> [(&'static str, bool); 1] {
    [("label", dto.label.is_some())]
}

/// The members only some formats take, and whether `dto` holds each.
fn format_members(dto: &ValueDto) -> [(&'static str, bool); 5] {
    [
        ("unit", dto.unit.is_some()),
        ("table", dto.table.is_some()),
        ("before", dto.before.is_some()),
        ("text", dto.text.is_some()),
        ("values", dto.values.is_some()),
    ]
}

/// The members that say what of the response is read: its paths and the character a name is cut at.
fn require_read_members(at: &MemberPointer<'_>, dto: &ValueDto) -> Checked<()> {
    require_path(Some(&dto.path), &at.member("path"))?;
    require_path(dto.second_path.as_ref(), &at.member("else"))?;
    require(
        dto.before
            .as_ref()
            .is_none_or(|before| is_one_printable_character(before)),
        &at.member("before"),
    )
}

/// Accepts an object when each member that is `given` is one of its `own_members`.
fn require_own_members(
    at: &MemberPointer<'_>,
    given: &[(&str, bool)],
    own_members: &[&str],
) -> Checked<()> {
    given.iter().try_for_each(|(name, is_given)| {
        require(!is_given || own_members.contains(name), &at.member(name))
    })
}

/// The member `name` of the object at `at`, which cannot be left out.
fn given_member<T>(at: &MemberPointer<'_>, name: &str, member: Option<T>) -> Checked<T> {
    member.ok_or_else(|| shape(&at.member(name)))
}

/// The entries of an object, each mapped by `entry`.
fn map_of<D, T>(
    at: &MemberPointer<'_>,
    dtos: UniqueNameMap<JsonObject<D>>,
    entry: impl Fn(&MemberPointer<'_>, D) -> Checked<T>,
) -> Checked<BTreeMap<String, T>> {
    let mut entries = BTreeMap::new();
    for (name, JsonObject(dto)) in dtos.into_entries() {
        let value = entry(&at.member(&name), dto)?;
        entries.insert(name, value);
    }
    Ok(entries)
}

/// The entries of a list, each mapped by `entry`.
fn list_of<D, T>(
    at: &MemberPointer<'_>,
    dtos: Vec<JsonObject<D>>,
    entry: impl Fn(&MemberPointer<'_>, D) -> Checked<T>,
) -> Checked<Vec<T>> {
    dtos.into_iter()
        .enumerate()
        .map(|(index, JsonObject(dto))| entry(&at.entry(index), dto))
        .collect()
}

/// As `list_of`, for a list that cannot be empty.
fn filled_list<D, T>(
    at: &MemberPointer<'_>,
    dtos: Vec<JsonObject<D>>,
    entry: impl Fn(&MemberPointer<'_>, D) -> Checked<T>,
) -> Checked<Vec<T>> {
    require(!dtos.is_empty(), at)?;
    list_of(at, dtos, entry)
}

/// As `filled_list`, for a list that can be left out.
fn optional_list<D, T>(
    at: &MemberPointer<'_>,
    dtos: Option<Vec<JsonObject<D>>>,
    entry: impl Fn(&MemberPointer<'_>, D) -> Checked<T>,
) -> Checked<Vec<T>> {
    dtos.map_or_else(|| Ok(Vec::new()), |dtos| filled_list(at, dtos, entry))
}

fn language_text(dto: LanguageTextDto) -> LanguageText {
    dto.into_map()
}

fn language_text_map(dto: UniqueNameMap<LanguageTextDto>) -> BTreeMap<String, LanguageText> {
    values_of(dto, language_text)
}

/// The entries of an object, each mapped by `value`. They are added one by one, as in every map and set
/// of a catalog: `collect` would put in the wasm a sort and a bulk build for each type.
fn values_of<D, T>(dtos: UniqueNameMap<D>, value: impl Fn(D) -> T) -> BTreeMap<String, T> {
    let mut entries = BTreeMap::new();
    entries.extend(dtos.into_entries().map(|(name, dto)| (name, value(dto))));
    entries
}

/// A list of texts per language, none of them empty.
fn language_texts(at: &MemberPointer<'_>, dto: LanguageTextsDto) -> Checked<LanguageTexts> {
    let texts = dto.into_map();
    texts
        .iter()
        .try_for_each(|(language, texts)| require(!texts.is_empty(), &at.member(language)))?;
    Ok(texts)
}

/// Accepts a path that is left out, is `.` or is member names joined by `.`, of [`LONGEST_PATH`]
/// characters at most.
fn require_path(path: Option<&String>, at: &MemberPointer<'_>) -> Checked<()> {
    require(
        path.is_none_or(|path| {
            path == "." || path.len() <= LONGEST_PATH && path.split('.').all(is_path_name)
        }),
        at,
    )
}

fn is_path_name(name: &str) -> bool {
    (1..=LONGEST_PATH_NAME).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

/// Whether `text` is one printable ASCII character, the space included.
fn is_one_printable_character(text: &str) -> bool {
    matches!(text.as_bytes(), [b' '..=b'~'])
}

fn require(holds: bool, at: &MemberPointer<'_>) -> Checked<()> {
    if holds { Ok(()) } else { Err(shape(at)) }
}

fn shape(at: &MemberPointer<'_>) -> CatalogError {
    CatalogError::at_pointer(CatalogFault::Shape, at)
}
