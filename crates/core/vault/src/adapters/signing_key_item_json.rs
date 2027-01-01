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
use crate::adapters::short_seed_key::fill_short_seed_key;
use crate::domain::{
    SecretDocument, ShortSigningKeySeed, SigningKeyName, SigningKeySeed, VaultError,
};

/// The version of the item document.
const ITEM_VERSION: u8 = 1;

/// The algorithm of a signing key whose seed is the 32 bytes of RFC 8032.
const LONG_SEED_ALGORITHM: &str = "ed25519";

/// The algorithm of a signing key with a short seed: the first half of its SHA-512 is those 32 bytes.
const SHORT_SEED_ALGORITHM: &str = "ed25519-from-sha512-half";

/// The length of the standard (padded) base64 text of a 32-byte seed, the longest that an item has.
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

/// The seed that an item keeps, whose size says its algorithm. No `Debug`: it holds the secret.
#[derive(Clone, Copy)]
pub(crate) enum KeptSeed<'a> {
    /// The 32 bytes of RFC 8032.
    Long(&'a [u8; 32]),
    /// The 16 bytes that those 32 are made from.
    Short(&'a [u8; 16]),
}

/// The signing key `name` held by `document`.
///
/// # Errors
///
/// [`VaultError::CorruptKeychainItem`] when `document` is not a valid item of `name`: not a JSON
/// object, another version, algorithm or name, a missing or unknown member, a value that is not
/// standard base64 of exactly the bytes that it must have, or a public key that is not that of the seed.
/// [`VaultError::SigningFailed`] when the library makes no key from the seed.
pub(crate) fn read_signing_key_item(
    document: &SecretDocument,
    name: &SigningKeyName,
) -> Result<Ed25519Key, VaultError> {
    let mut seed = Zeroizing::new([0_u8; 32]);
    let public_key = fill_seed(document, name, &mut seed)?;
    Ed25519Key::new(&seed, public_key)
}

/// The 32 bytes of the signing key `name` held by `document`, once they made the key that signs. With a
/// short seed they are not in the item, and are made from it.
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

/// The short seed of the signing key `name` held by `document`, once it made the key that signs.
///
/// # Errors
///
/// Those of [`read_signing_key_item`], for the same documents, and [`VaultError::NoShortSeed`] when the
/// key was not made with a short seed.
pub(crate) fn read_short_seed(
    document: &SecretDocument,
    name: &SigningKeyName,
) -> Result<ShortSigningKeySeed, VaultError> {
    read_signing_key_item(document, name)?;
    let item = read_item(document, name)?;
    if item.algorithm != SHORT_SEED_ALGORITHM {
        return Err(VaultError::NoShortSeed);
    }
    let mut short_seed = Box::new(Zeroizing::new([0_u8; 16]));
    decode(item.seed, &mut short_seed)?;
    Ok(ShortSigningKeySeed::new(short_seed))
}

/// Fills `seed` with the 32 bytes of the key that `document` holds for `name`, hashed from the short
/// seed when it holds one, and gives the public key that it holds. It leaves no other copy of a seed.
/// Whether they match is left to [`Ed25519Key::new`].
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
    let item = read_item(document, name)?;
    match item.algorithm {
        LONG_SEED_ALGORITHM => decode(item.seed, seed)?,
        SHORT_SEED_ALGORITHM => {
            let mut short_seed = Zeroizing::new([0_u8; 16]);
            decode(item.seed, &mut short_seed)?;
            fill_short_seed_key(&short_seed, seed);
        }
        _ => return Err(VaultError::CorruptKeychainItem),
    }
    let mut public_key = [0_u8; 32];
    decode(item.public_key, &mut public_key)?;
    Ok(public_key)
}

/// The members of `document`, of this version and of `name`. The algorithm, the seed and the public key
/// are as they are written, not checked.
///
/// # Errors
///
/// [`VaultError::CorruptKeychainItem`] when `document` is not a JSON object with exactly the members of
/// an item, or has another version or name.
fn read_item<'a>(
    document: &'a SecretDocument,
    name: &SigningKeyName,
) -> Result<ItemDocument<'a>, VaultError> {
    // Serde also reads a struct from a list of its values.
    if !document.bytes().starts_with(b"{") {
        return Err(VaultError::CorruptKeychainItem);
    }
    let item: ItemDocument<'a> =
        serde_json::from_slice(document.bytes()).map_err(|_| VaultError::CorruptKeychainItem)?;
    if (item.v, item.name) != (ITEM_VERSION, name.as_str()) {
        return Err(VaultError::CorruptKeychainItem);
    }
    Ok(item)
}

/// The item document of the signing key `name`, every copy of the seed text in a zeroized buffer.
///
/// # Errors
///
/// [`VaultError::CorruptKeychainItem`] when the document cannot be written.
pub(crate) fn write_signing_key_item(
    name: &SigningKeyName,
    seed: KeptSeed<'_>,
    public_key: &[u8; 32],
) -> Result<SecretDocument, VaultError> {
    let (algorithm, seed) = match seed {
        KeptSeed::Long(seed) => (LONG_SEED_ALGORITHM, seed.as_slice()),
        KeptSeed::Short(seed) => (SHORT_SEED_ALGORITHM, seed.as_slice()),
    };
    let mut encoded_seed = Zeroizing::new([0_u8; ENCODED_SEED_LEN]);
    let encoded_len = STANDARD
        .encode_slice(seed, encoded_seed.as_mut_slice())
        .map_err(|_| VaultError::CorruptKeychainItem)?;
    measured_document(ItemDocument {
        v: ITEM_VERSION,
        algorithm,
        name: name.as_str(),
        seed: encoded_seed
            .get(..encoded_len)
            .and_then(|text| std::str::from_utf8(text).ok())
            .ok_or(VaultError::CorruptKeychainItem)?,
        public_key: &STANDARD.encode(public_key),
    })
}

/// Fills `bytes` with those of the standard base64 `text`, with no other copy of them.
///
/// # Errors
///
/// [`VaultError::CorruptKeychainItem`] when `text` is not standard base64 of exactly `N` bytes.
fn decode<const N: usize>(text: &str, bytes: &mut [u8; N]) -> Result<(), VaultError> {
    match STANDARD.decode_slice(text, bytes) {
        Ok(len) if len == N => Ok(()),
        _ => Err(VaultError::CorruptKeychainItem),
    }
}
