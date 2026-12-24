// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirement "Secrets never printed". Covered: of scenario "File key and keychain secret
//! print REDACTED" the keychain secret, through the public `SecretDocument`, and scenario "Errors
//! carry no key material", through `Vault`. The redaction of the file key and of the master key are
//! in-crate unit tests (only the crate builds them).

mod errors_carry_no_key_material;
mod keychain_secret_prints_redacted;
