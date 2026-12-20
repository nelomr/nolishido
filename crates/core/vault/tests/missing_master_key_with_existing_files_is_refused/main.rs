// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirement "Missing master key with existing files is refused" (Q5, G30 S7), through
//! `Vault`'s public `KeyProvider` API with this area's in-memory keychain and the real
//! `AwsLcRandomBytes` (no `RandomBytes` fake: the trait is sealed, G30 H1). Covered: scenario "Lost
//! keychain item is not replaced".

mod lost_keychain_item_is_not_replaced;
mod memory_keychain;
