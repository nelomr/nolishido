// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

#![cfg(not(target_arch = "wasm32"))]
// `regex`, the reference for the hidden characters, is no dependency of the wasm32 build.

//! Catalog format scenarios, driven through `parse_catalog`, `render_answer` and `build_request`, and
//! through what a checked catalog gives to read: each catalog is the minimal catalog of a chain of
//! branches, or the sample catalog of a library where a scenario names it, with the change its scenario
//! names; each refusal of a catalog is compared by its code and its place, each answer by its lines or its
//! code, each request by its text or its refusal, and what is read by its values. One file per
//! requirement, one test per scenario.

mod aliases;
mod answer_lines_from_the_response;
mod answered_and_listed_only_types;
mod blocks_shown_only_when_a_member_is_sent;
mod bounded_answers;
mod bounded_catalog;
mod bounded_patterns;
mod bounded_words;
mod built_requests;
mod catalog_refusals_say_where;
mod catalog_schema_version;
mod checked_catalog_can_be_read;
mod closed_members_and_formats;
mod every_text_in_every_declared_language;
mod fields_come_from_the_template;
mod fixed_words_belong_to_the_pack;
mod flags_and_enum_words;
mod form_of_a_value;
mod groups;
mod help_of_a_value;
mod inputs_in_use;
mod inputs_of_the_type;
mod inputs_that_the_order_fills;
mod kinds_agree_with_their_own_examples;
mod labels_of_values;
mod language_of_an_answer;
mod lists;
mod lists_of_a_catalog;
mod lists_of_values;
mod members_of_schema_2;
mod members_of_schema_3;
mod minimal_catalog;
mod missing_values;
mod name_and_place_of_a_value;
mod name_of_a_value;
mod names_from_a_table;
mod names_resolve;
mod names_that_the_order_takes;
mod number_text;
mod numbers_are_the_same_in_every_build;
mod pieces_of_a_line;
mod placeholders_match_their_values;
mod readable_response_text;
mod reading_aids_of_an_input;
mod refusal_over_a_limit;
mod rendered_answers;
mod request_of_a_route;
mod required_amount;
mod response_text_cannot_add_a_line;
mod routes;
mod rows;
mod rows_are_told;
mod rows_left_out_are_data;
mod safe_texts;
mod sample_previews;
mod second_path;
mod seen_line;
mod seen_piece;
mod split_values;
mod texts_are_read;
mod unit_of_an_amount;
mod values_cannot_change_the_route;
mod values_fit_their_kind;
mod what_an_amount_counts;
mod what_an_input_takes;
mod what_is_left_out;
mod what_is_received_is_told_apart;
mod words_with_a_letter;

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
