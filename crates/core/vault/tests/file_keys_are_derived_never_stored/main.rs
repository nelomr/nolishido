// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirement "File keys are derived, never stored" (Q7, G30 S7), through `Vault`'s public
//! `KeyProvider` API with this area's seeded and in-memory keychains and the real
//! `AwsLcRandomBytes` (no `RandomBytes` fake: the trait is sealed, G30 H1). Covered: scenarios
//! "File key matches the HKDF-SHA256 derivation", "Different file ids get different keys" and
//! "Deriving a file key writes nothing to the keychain".

mod deriving_a_file_key_writes_nothing_to_the_keychain;
mod different_file_ids_get_different_keys;
mod file_key_matches_the_hkdf_sha256_derivation;
mod memory_keychain;
mod seeded_keychain;
