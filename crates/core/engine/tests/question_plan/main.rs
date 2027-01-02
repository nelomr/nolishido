// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Question plan scenarios, driven through `Engine::plan` over a small pack of a library, which the tests
//! sign and load through `verify_pack`: each plan is compared by what it shows, and each refusal by its code
//! and the input it names. One file per requirement, and one test per scenario. The programs that must not
//! compile are examples in the documentation of `Engine`, `Plan` and `PlannedRequest`.

// The pack is hashed with `AwsLcSha256`, which wasm32 builds do not have.
#![cfg(not(target_arch = "wasm32"))]

mod amount_goes_with_what_it_counts;
mod built_engine;
mod checks_of_values_by_kind;
mod cost_of_a_plan;
mod engine_without_a_module_of_the_pack;
mod every_value_passes_the_guard;
mod modules_of_an_engine;
mod no_value_hides_a_character;
mod one_plan_gives_one_request;
mod only_the_engine_makes_a_plan;
mod plan_is_not_for_a_log;
mod plan_knows_its_pack;
mod question_can_be_planned_again;
mod sample_pack;
mod shown_plan;
mod signed_pack;
mod unit_of_an_amount;
mod values_that_a_plan_shows;
mod what_a_plan_shows;
mod what_refuses_a_request_refuses_a_plan;
mod what_was_left_out;
