// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Input guard scenarios, driven through `InputGuard::admit` and `InputGuard::module_ids`: each text is
//! compared by its verdict, by what is read from it once admitted, or by what is printed of it. Keys are
//! built from generated numbers and joined parts, so no file holds one. One file per requirement, the two
//! general forms of a key together, and one test per scenario.

mod byte_list;
mod detectors_of_the_build;
mod direction_of_a_text;
mod invisible_characters_hide_no_secret;
mod length_of_a_text;
mod only_admitted_text_is_read;
mod pem_text;
mod refusal_tells_nothing_of_the_text;
mod secrets_of_a_general_form;
mod verdict;
mod word_detector;
