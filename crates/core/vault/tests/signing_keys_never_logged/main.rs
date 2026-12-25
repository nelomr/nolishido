// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirement "A signing key leaves the vault only by its export", through the public functions
//! of `Vault` with the in-memory keychain and the items of the tests of the signing keys. Covered:
//! scenario "Log at its most detailed level". A program of its own, since a process has one logger.

mod capturing_logger;
#[path = "../signing_keys/corrupt_items.rs"]
mod corrupt_items;
#[path = "../signing_keys/known_item.rs"]
mod known_item;
mod log_at_its_most_detailed_level;
#[path = "../signing_keys/memory_keychain.rs"]
mod memory_keychain;
mod needles;
#[path = "../signing_keys/notes_vault.rs"]
mod notes_vault;
#[path = "../signing_keys/stored_bytes.rs"]
mod stored_bytes;
mod used_key;
