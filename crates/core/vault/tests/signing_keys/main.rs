// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirements "A signing key is made once, by the vault", "The vault signs the bytes given",
//! "The item of a signing key has one format", "A keychain that fails is not a missing key", "A signing
//! key is exported when it is asked for", "A signing key can be made with a short seed" and "A short seed
//! is exported when it is asked for", through the public functions of `Vault` with this area's in-memory
//! keychain. Covered: all their scenarios but four. "System with no random bytes" and "Short seed as it is
//! kept" are unit tests beside the code, since only the crate can give the vault another source of random
//! bytes; "Hidden key when one with a short seed is asked for" is with the keys that are never replaced, and
//! "Exported short seed prints REDACTED" with the secrets that are never printed. Also "Errors of a corrupt
//! item" of "A signing key leaves the vault only by its export"; and "Trust domain and signing key with the
//! same text" of "Keychain service is the app's bundle id".

mod corrupt_items;
mod eight_calls_at_once;
mod errors_of_a_corrupt_item;
mod export_of_a_corrupt_item;
mod export_of_a_name_with_no_key;
mod export_of_a_short_seed_that_is_not_there;
mod export_with_a_keychain_that_cannot_be_read;
#[path = "../keychain_unavailable_is_refused/failing_keychain.rs"]
mod failing_keychain;
mod item_as_it_is_written;
mod item_copied_to_another_name;
mod item_of_a_known_key;
mod item_of_a_known_short_seed;
mod item_of_a_short_seed_that_is_not_of_this_format;
mod item_that_is_not_of_this_format;
mod key_made_and_read_back;
mod key_that_the_vault_made_is_exported;
mod keychain_that_cannot_be_read;
mod keychain_that_keeps_something_else;
mod known_item;
mod known_key_exported;
mod known_short_seed_exported;
mod known_short_seed_item;
mod memory_keychain;
mod name_that_has_a_key_already;
mod name_that_has_a_key_of_the_other_kind;
mod name_with_no_key;
mod notes_vault;
mod stored_bytes;
mod trust_domain_and_signing_key_with_the_same_text;
mod vectors_of_rfc_8032;
mod whole_seed_is_random;
