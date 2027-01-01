// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Adapters of the ports: the vault facade, the keychain item documents, key derivation, signatures
//! and random bytes.

mod aws_lc_ed25519;
mod aws_lc_random_bytes;
mod hkdf_file_key;
mod keychain_item_json;
mod measured_document;
#[cfg(all(feature = "os-keychain", any(target_os = "macos", windows)))]
mod os_keychain;
mod short_seed_key;
mod signing_key_item_json;
mod vault;
mod vault_key_provider;

pub(crate) use aws_lc_random_bytes::AwsLcRandomBytes;
#[cfg(all(feature = "os-keychain", any(target_os = "macos", windows)))]
pub use os_keychain::OsKeychain;
pub use vault::Vault;
