// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirement "File keys are derived, never stored" (Q7, G30 S7), through `Vault`'s public
//! `KeyProvider` API with this area's seeded keychain and the real `AwsLcRandomBytes` (no
//! `RandomBytes` fake: the trait is sealed, G30 H1). Covered: scenario "File key matches the
//! HKDF-SHA256 derivation".

mod file_key_matches_the_hkdf_sha256_derivation;
mod seeded_keychain;
