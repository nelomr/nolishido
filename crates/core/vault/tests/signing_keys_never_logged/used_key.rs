// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A signing key made, asked for, used and exported, as a program would, and the secrets that this had.

use std::sync::Arc;

use nolishido_vault::VaultError;

use crate::memory_keychain::MemoryKeychain;
use crate::notes_vault::{key_name, notes_vault};
use crate::stored_bytes::stored_bytes;

/// The 11 bytes to sign.
const BYTES: &[u8] = b"hello notes";

/// Makes the key `first` in an empty keychain, asks for its public key, signs [`BYTES`] and exports
/// it. Gives the name and the bytes of each secret that a log line must not have.
pub fn use_a_new_key() -> Result<Vec<(&'static str, Vec<u8>)>, VaultError> {
    let keychain = Arc::new(MemoryKeychain::with_items(&[]));
    let vault = notes_vault(keychain.clone())?;
    let first = key_name("first")?;
    vault.make_signing_key(&first)?;
    vault
        .signing_public_key(&first)?
        .ok_or(VaultError::MissingSigningKey)?;
    let signature = vault.sign(&first, BYTES)?;
    vault.export_signing_key(&first)?;
    let seed = keychain
        .text("signing-key.first")
        .and_then(|text| stored_bytes(&text, "seed"))
        .ok_or(VaultError::CorruptKeychainItem)?;
    Ok(vec![
        ("the seed that was made", seed),
        ("the bytes", BYTES.to_vec()),
        ("the signature", signature.to_vec()),
    ])
}
