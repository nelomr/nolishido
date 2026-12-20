// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirement "One master key per trust domain in the OS keychain" (Q4, Q5, G30 S7), through
//! `Vault`'s public `KeyProvider` API with this area's in-memory keychain and the real
//! `AwsLcRandomBytes` (no `RandomBytes` fake: the trait is sealed, G30 H1). Covered: scenarios
//! "First request creates one keychain item", "Later requests reuse the stored master key" and "Two
//! trust domains get two master keys".

mod first_request_creates_one_keychain_item;
mod later_requests_reuse_the_stored_master_key;
mod memory_keychain;
mod two_trust_domains_get_two_master_keys;
