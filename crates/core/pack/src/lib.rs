// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pack facade: the pack format and the install checks over the trust chain.

mod adapters;
mod domain;

/// Compiles the examples of the README as documentation tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;

pub use adapters::{
    PublisherKeyPair, install, parse_catalog, readable_response, render_answer, validate_pack,
    verify_pack,
};
pub use domain::{
    Answer, AnswerLine, AnswerRequest, Catalog, CatalogError, EntryField, InstallMetadata,
    InstallPorts, InstallRequest, InstalledPack, LinePiece, LoadRequest, MOST_PACK_BYTES,
    MemberFault, Mode, Oversize, PackError, PreviewError, Profile, QuestionType, RowsFrom, Scope,
    Section, Topic, TypeInput, ValueForm, VerifiedPack, answer_fields, build_request,
    is_hidden_character,
};
