// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

#![cfg(not(target_arch = "wasm32"))]
// `regex`, the reference for the hidden characters, is no dependency of the wasm32 build.

//! Catalog format scenarios, driven through `parse_catalog`: each catalog is the minimal catalog of a
//! chain of branches with the change its scenario names, and each refusal is compared by its code and
//! its place. One file per requirement, one test per scenario.

mod answered_and_listed_only_types;
mod bounded_catalog;
mod bounded_patterns;
mod catalog_refusals_say_where;
mod catalog_schema_version;
mod closed_members_and_formats;
mod every_text_in_every_declared_language;
mod fixed_words_belong_to_the_pack;
mod inputs_in_use;
mod kinds_agree_with_their_own_examples;
mod minimal_catalog;
mod names_resolve;
mod placeholders_match_their_values;
mod routes;
mod safe_texts;

/// The code and the place of the refusal of the catalog text `catalog`; nothing when it is accepted.
fn refusal(catalog: &str) -> Option<(String, String)> {
    nolishido_pack::parse_catalog(catalog.as_bytes())
        .err()
        .map(|error| (error.code().to_owned(), error.at()))
}

/// The refusal a scenario expects: `code` at `place`.
fn refused(code: &str, place: &str) -> (String, String) {
    (code.to_owned(), place.to_owned())
}
