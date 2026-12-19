// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirement "Secrets never printed" (G26, G27 items 3 and 7), through the public
//! `FileKey` and `SecretDocument`. Covered: scenario "File key and keychain secret print REDACTED".
//! The master key's redaction is an in-crate unit test (`MasterKey` is `pub(crate)`) and "Errors
//! carry no key material" goes through `Vault` (G26).

mod file_key_and_keychain_secret_print_redacted;
