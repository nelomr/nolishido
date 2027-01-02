// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pure pack rules: no I/O, no clock, no framework.

mod api_host_policy;
mod catalog;
mod host_name;
mod install_request;
mod installed_pack;
mod listed_trust_root;
mod load_request;
mod manifest;
mod media_type;
mod module_policy;
mod pack_error;
mod pack_payload_type;
mod pack_rollback;
mod recorded_publisher;
mod registry_entry_check;
mod seen_pack;
mod shown_text;
mod size_limits;
mod verified_pack;

pub(crate) use api_host_policy::require_allowed_host;
pub(crate) use catalog::{
    AmountUnit, AnswerBlock, BlockRows, CatalogFault, CatalogParts, ChoiceValues, InputKind,
    KindForm, LanguageText, LanguageTexts, MOST_VALUES, MemberPointer, NameTable, RefusalRule,
    RequestPart, ResponseNumber, ResponseValue, Template, TemplateValue, ValueFormat, ValuePattern,
    ValueSplit, WireParameter, answer_from, answered_type, readable_text, require_bounded_values,
    require_declared_names, require_given_inputs,
};
pub use catalog::{
    Answer, AnswerLine, AnswerRequest, Catalog, CatalogError, LinePiece, Mode, PreviewError,
    Profile, QuestionType, RowsFrom, Scope, Topic, TypeInput, ValueForm, answer_fields,
    build_request, is_hidden_character,
};
pub use install_request::{InstallMetadata, InstallPorts, InstallRequest};
pub use installed_pack::InstalledPack;
pub(crate) use listed_trust_root::listed_trust_root;
pub use load_request::LoadRequest;
pub(crate) use manifest::{
    Manifest, ManifestParts, require_known_format_version, require_sections,
};
pub(crate) use module_policy::require_built_in_modules;
pub use pack_error::{EntryField, MemberFault, Oversize, PackError, Section};
pub(crate) use pack_payload_type::{PACK_PAYLOAD_TYPE, pack_payload};
pub(crate) use pack_rollback::{pack_item, require_not_rolled_back, signed_pack_item};
pub(crate) use recorded_publisher::require_recorded_publisher;
pub(crate) use registry_entry_check::{
    require_entry, require_entry_size, require_manifest_matches, require_sha256,
};
pub(crate) use seen_pack::SeenPack;
pub use size_limits::MOST_PACK_BYTES;
pub(crate) use size_limits::{
    MOST_MANIFEST_VALUES, require_asset_size, require_manifest_values, require_pack_size,
};
pub(crate) use verified_pack::VerifiedManifest;
pub use verified_pack::VerifiedPack;
