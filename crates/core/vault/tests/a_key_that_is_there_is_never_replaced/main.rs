// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirement "A key that is there is never replaced by a new one", through the public functions
//! of `Vault` over keychains in memory that hide the items they have. Covered: scenarios "Keychain that
//! says once that there is none" and "Keychain that never shows the item it has". Its third one needs the
//! real OS keychain.

mod earlier_keys;
mod keychain_that_never_shows_the_item_it_has;
mod keychain_that_says_once_that_there_is_none;
#[path = "../signing_keys/memory_keychain.rs"]
mod memory_keychain;
#[path = "../signing_keys/notes_vault.rs"]
mod notes_vault;
