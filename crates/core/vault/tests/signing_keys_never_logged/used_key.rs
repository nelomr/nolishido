// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Two signing keys made, asked for, used and exported, as a program would, and the secrets that this had.

use std::sync::Arc;

use aws_lc_rs::digest::{SHA512, digest};
use nolishido_vault::{SigningKeyName, Vault, VaultError};

use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};
use crate::stored_bytes::stored_bytes;

/// The 11 bytes to sign.
const BYTES: &[u8] = b"hello notes";

/// Makes the key `first`, and `second` with a short seed, in an empty keychain. Asks for the public key of
/// each, signs [`BYTES`] with it and exports it, `second` as its short seed. Asks for the short seed of
/// `first` too, which has none. Gives the name and the bytes of each secret that a log line must not have.
pub fn use_two_new_keys() -> Result<Vec<(&'static str, Vec<u8>)>, VaultError> {
    let keychain = Arc::new(MemoryKeychain::with_items(&[]));
    let vault = notes_vault(keychain.clone())?;
    let first = key_name("first")?;
    let second = key_name("second")?;

    vault.make_signing_key(&first)?;
    let signature_of_first = ask_and_sign(&vault, &first)?;
    vault.export_signing_key(&first)?;
    let refused = vault.export_short_seed(&first);
    assert!(
        matches!(refused, Err(VaultError::NoShortSeed)),
        "the vault must say that `first` was not made with a short seed, got {refused:?}"
    );

    vault.make_signing_key_with_short_seed(&second)?;
    let signature_of_second = ask_and_sign(&vault, &second)?;
    vault.export_short_seed(&second)?;

    let long_seed = kept_seed(&keychain, "signing-key.first")?;
    let short_seed = kept_seed(&keychain, "signing-key.second")?;
    // Made here and not exported, since the export would add a line that says that `second` was exported.
    let key_of_second = digest(&SHA512, &short_seed).as_ref()[..32].to_vec();
    Ok(vec![
        ("the seed of `first`", long_seed),
        ("the short seed of `second`", short_seed),
        ("the 32 bytes of the key of `second`", key_of_second),
        ("the bytes", BYTES.to_vec()),
        ("the signature of `first`", signature_of_first),
        ("the signature of `second`", signature_of_second),
    ])
}

/// Asks for the public key of `name` and gives the signature of [`BYTES`] with it.
fn ask_and_sign(vault: &Vault, name: &SigningKeyName) -> Result<Vec<u8>, VaultError> {
    vault
        .signing_public_key(name)?
        .ok_or(VaultError::MissingSigningKey)?;
    Ok(vault.sign(name, BYTES)?.to_vec())
}

/// The bytes of the seed that the item `account` of `keychain` has.
fn kept_seed(keychain: &MemoryKeychain, account: &str) -> Result<Vec<u8>, VaultError> {
    keychain
        .text(account)
        .and_then(|text| stored_bytes(&text, "seed"))
        .ok_or(VaultError::CorruptKeychainItem)
}
