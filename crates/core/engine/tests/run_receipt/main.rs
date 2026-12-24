// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Run and receipt scenarios, driven through `PlannedRequest::finish` and `finish_paid` over the
//! sample pack of `nolishido-pack` and the responses recorded for it: each run is compared by its
//! lines or the code of its failure, by what its receipt holds, and by what follows its lines in
//! each mode. One file per requirement, and one test per scenario. That no request is ended twice
//! is an example that does not compile, in the documentation of `PlannedRequest::finish`.

// The pack is hashed with `AwsLcSha256`, which wasm32 builds do not have.
#![cfg(not(target_arch = "wasm32"))]

mod cost_says_whether_a_payment_went;
mod ended_run;
mod one_reply_ends_one_run;
mod only_json_of_status_200_is_read;
mod reply_says_whether_its_body_is_read;
mod response_that_gives_no_answer;
mod run_is_not_for_a_log;
mod run_sent_again_with_a_payment;
mod run_with_no_reply;
mod sample_library;
#[path = "../question_plan/signed_pack.rs"]
mod signed_pack;
mod size_of_a_reply;
mod status_that_is_a_failure;
mod what_a_receipt_holds;
mod what_each_mode_shows;
mod when_to_ask_again;
