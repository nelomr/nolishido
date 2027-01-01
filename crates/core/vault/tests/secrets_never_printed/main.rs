// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirement "Secrets never printed". Covered: of scenario "File key and keychain secret
//! print REDACTED" the keychain secret, through the public `SecretDocument`, and scenarios "Exported
//! key prints REDACTED" and "Errors carry no key material", through `Vault`. The redaction of the file
//! key and of the master key are in-crate unit tests (only the crate builds them). Also "Exported short
//! seed prints REDACTED" of the requirement "A short seed is exported when it is asked for".

mod errors_carry_no_key_material;
mod exported_key_prints_redacted;
mod exported_short_seed_prints_redacted;
mod keychain_secret_prints_redacted;
#[path = "../signing_keys/known_item.rs"]
mod known_item;
#[path = "../signing_keys/known_short_seed_item.rs"]
mod known_short_seed_item;
#[path = "../signing_keys/notes_vault.rs"]
mod notes_vault;
#[path = "../file_keys_are_derived_never_stored/seeded_keychain.rs"]
mod seeded_keychain;
