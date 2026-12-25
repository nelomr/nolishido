// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The keychain item document of a signing key: one JSON object with its version, algorithm and name,
//! and the seed and the public key in standard base64.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::adapters::aws_lc_ed25519::Ed25519Key;
use crate::adapters::measured_document::measured_document;
use crate::domain::{SecretDocument, SigningKeyName, SigningKeySeed, VaultError};

/// The version of the item document.
const ITEM_VERSION: u8 = 1;

/// The only algorithm of a signing key.
const ALGORITHM: &str = "ed25519";

/// The length of the standard (padded) base64 text of a 32-byte seed.
const ENCODED_SEED_LEN: usize = 4 * 32_usize.div_ceil(3);

/// The item document, borrowing the encoded seed. No `Debug`: it holds the seed text. Every member is
/// required and no other is accepted; they are written in this order.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemDocument<'a> {
    v: u8,
    algorithm: &'a str,
    name: &'a str,
    seed: &'a str,
    public_key: &'a str,
}

/// The signing key `name` held by `document`.
///
/// # Errors
///
/// [`VaultError::CorruptKeychainItem`] when `document` is not a valid item of `name`: not a JSON
/// object, another version, algorithm or name, a missing or unknown member, a value that is not
/// standard base64 of exactly 32 bytes, or a public key that is not that of the seed.
/// [`VaultError::SigningFailed`] when the library makes no key from the seed.
pub(crate) fn read_signing_key_item(
    document: &SecretDocument,
    name: &SigningKeyName,
) -> Result<Ed25519Key, VaultError> {
    let mut seed = Zeroizing::new([0_u8; 32]);
    let public_key = fill_seed(document, name, &mut seed)?;
    Ed25519Key::new(&seed, public_key)
}

/// The seed of the signing key `name` held by `document`, once it made the key that signs.
///
/// # Errors
///
/// Those of [`read_signing_key_item`], for the same documents.
pub(crate) fn read_signing_key_seed(
    document: &SecretDocument,
    name: &SigningKeyName,
) -> Result<SigningKeySeed, VaultError> {
    let mut seed = Box::new(Zeroizing::new([0_u8; 32]));
    let public_key = fill_seed(document, name, &mut seed)?;
    Ed25519Key::new(&seed, public_key)?;
    Ok(SigningKeySeed::new(seed))
}

/// Fills `seed` with the seed that `document` holds for `name`, with no other copy of it, and gives
/// the public key that it holds. Whether they match is left to [`Ed25519Key::new`].
///
/// # Errors
///
/// [`VaultError::CorruptKeychainItem`] when `document` is not a valid item of `name`, for any reason
/// but a public key that is not that of the seed.
fn fill_seed(
    document: &SecretDocument,
    name: &SigningKeyName,
    seed: &mut [u8; 32],
) -> Result<[u8; 32], VaultError> {
    // Serde also reads a struct from a list of its values.
    if !document.bytes().starts_with(b"{") {
        return Err(VaultError::CorruptKeychainItem);
    }
    let item: ItemDocument<'_> =
        serde_json::from_slice(document.bytes()).map_err(|_| VaultError::CorruptKeychainItem)?;
    if (item.v, item.algorithm, item.name) != (ITEM_VERSION, ALGORITHM, name.as_str()) {
        return Err(VaultError::CorruptKeychainItem);
    }
    decode(item.seed, seed)?;
    let mut public_key = [0_u8; 32];
    decode(item.public_key, &mut public_key)?;
    Ok(public_key)
}

/// The item document of the signing key `name`, every copy of the seed text in a zeroized buffer.
///
/// # Errors
///
/// [`VaultError::CorruptKeychainItem`] when the document cannot be written.
pub(crate) fn write_signing_key_item(
    name: &SigningKeyName,
    seed: &[u8; 32],
    public_key: &[u8; 32],
) -> Result<SecretDocument, VaultError> {
    let mut encoded_seed = Zeroizing::new([0_u8; ENCODED_SEED_LEN]);
    STANDARD
        .encode_slice(seed, encoded_seed.as_mut_slice())
        .map_err(|_| VaultError::CorruptKeychainItem)?;
    measured_document(ItemDocument {
        v: ITEM_VERSION,
        algorithm: ALGORITHM,
        name: name.as_str(),
        seed: std::str::from_utf8(encoded_seed.as_slice())
            .map_err(|_| VaultError::CorruptKeychainItem)?,
        public_key: &STANDARD.encode(public_key),
    })
}

/// Fills `bytes` with those of the standard base64 `text`, with no other copy of them.
///
/// # Errors
///
/// [`VaultError::CorruptKeychainItem`] when `text` is not standard base64 of exactly 32 bytes.
fn decode(text: &str, bytes: &mut [u8; 32]) -> Result<(), VaultError> {
    match STANDARD.decode_slice(text, bytes) {
        Ok(32) => Ok(()),
        _ => Err(VaultError::CorruptKeychainItem),
    }
}
