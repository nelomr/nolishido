// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the messages of a 402 and of its payment say, driven through the public functions with texts made
//! here. Covered, one test per scenario:
//! - only one plain message is read: a header at its limit and over it, base64 written in another way, texts
//!   that are not one JSON object, a repeated name and another version;
//! - what a 402 asks is given as it was received: two ways to pay, members that are not given and an empty
//!   list;
//! - challenge without its resource or its list is refused: each member that it must have;
//! - amount is an exact text: amounts that are given and amounts that are left out;
//! - way to pay that breaks a rule is left out: networks, names and receivers, seconds and extra data;
//! - payment repeats what was asked: the message of a signed payment, a way to pay of another challenge, a
//!   challenge with no extensions, a payload that is no object and a message at its limit and over it;
//! - what a settlement says is not judged: a payment that was settled, a settlement that may still end, a reason
//!   that is no code and settlements that break a rule;
//! - debug text and errors say nothing of who pays: the debug text of each type and the text of an error.

mod amount_is_an_exact_text;
mod challenge_text;
mod challenge_without_its_resource_or_its_list_is_refused;
mod debug_text_and_errors_say_nothing_of_who_pays;
mod only_one_plain_message_is_read;
mod payment_repeats_what_was_asked;
mod read_challenge;
mod way_to_pay_that_breaks_a_rule_is_left_out;
mod what_a_402_asks_is_given_as_it_was_received;
mod what_a_settlement_says_is_not_judged;
