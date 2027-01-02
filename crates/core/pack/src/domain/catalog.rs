// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The catalog of a pack: its question types and the rules a catalog must keep.

mod amount_unit;
mod answer_fields;
mod answer_rendering;
mod answer_template;
mod catalog_error;
mod checked_catalog;
mod decimal_comparison;
mod input_check;
mod input_kind;
mod input_use_check;
mod kind_check;
mod language_check;
mod limit_check;
mod line_pieces;
mod mode;
mod name_check;
mod pattern_text;
mod percent_encoding;
mod placeholder_check;
mod preview_error;
mod profile;
mod question_type;
mod readable_response;
mod reference_check;
mod refusal_rule;
mod request_building;
mod response_value;
mod route_check;
mod text_check;
mod topic;
mod type_form_check;
mod value_text;

pub(crate) use amount_unit::AmountUnit;
pub use answer_fields::answer_fields;
pub(crate) use answer_rendering::answer_from;
pub use answer_rendering::{Answer, AnswerLine, AnswerRequest};
pub use answer_template::RowsFrom;
pub(crate) use answer_template::{
    AnswerBlock, BlockRows, NameTable, Template, TemplateValue, ValueFormat,
};
pub use catalog_error::CatalogError;
pub(crate) use catalog_error::{CatalogFault, MemberPointer};
pub use checked_catalog::{Catalog, Scope};
pub(crate) use checked_catalog::{CatalogParts, answered_type};
pub(crate) use input_check::{require_declared_names, require_given_inputs};
pub(crate) use input_kind::{ChoiceValues, InputKind, KindForm};
pub(crate) use language_check::{LanguageText, LanguageTexts, holds_exactly};
pub(crate) use limit_check::{MOST_VALUES, require_bounded_values};
pub use line_pieces::{LinePiece, ValueForm};
pub use mode::Mode;
pub(crate) use name_check::is_id;
pub use nolishido_trust::is_hidden_character;
pub(crate) use pattern_text::ValuePattern;
pub use preview_error::PreviewError;
pub use profile::Profile;
pub use question_type::{QuestionType, TypeInput};
pub(crate) use question_type::{RequestPart, ValueSplit, WireParameter};
pub(crate) use readable_response::readable_text;
pub(crate) use refusal_rule::RefusalRule;
pub use request_building::build_request;
pub(crate) use response_value::{ResponseNumber, ResponseValue};
pub(crate) use text_check::{has_letter_or_digit, is_plain_character, is_safe_text};
pub use topic::Topic;
