// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirement "Keychain service is the app's bundle id" (Q4, Q9a, G30 S7, G30 S9), through
//! `Vault`'s public `KeyProvider` API with this area's in-memory keychain and the real
//! `AwsLcRandomBytes` (no `RandomBytes` fake: the trait is sealed, G30 H1). Covered: scenario "Two
//! apps with different bundle ids share no keychain entry".

mod memory_keychain;
mod two_apps_with_different_bundle_ids_share_no_keychain_entry;
