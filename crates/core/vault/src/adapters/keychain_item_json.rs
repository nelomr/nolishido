// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The keychain item document: JSON with the base64 master key, mapped to and from domain types.

use std::collections::BTreeMap;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::domain::{MasterKey, SecretDocument, VaultError};

/// The version of the keychain item document this adapter writes.
const ITEM_VERSION: u8 = 1;

/// The length of the standard (padded) base64 text of a 32-byte master key.
const ENCODED_KEY_LEN: usize = 4 * 32_usize.div_ceil(3);

/// A writer that keeps no bytes and only adds up how many it is given, so the document length is
/// measured before its buffer is allocated. It saturates instead of overflowing (a saturated length
/// cannot be reserved and is refused) and never fails.
struct ByteCount(usize);

impl std::io::Write for ByteCount {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0 = self.0.saturating_add(buf.len());
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// A keychain item: the trust domain's master key and the cipher format version recorded for each
/// file id. No `Debug`: it holds the master key.
pub(crate) struct KeychainItem {
    /// The trust domain's master key.
    pub(crate) master_key: MasterKey,
    /// The cipher format version recorded for each file id.
    pub(crate) files: BTreeMap<String, u16>,
}

/// The keychain item document as written, borrowing the encoded master key. No `Debug`: it holds
/// the key text.
#[derive(Serialize)]
struct WrittenItem<'a> {
    v: u8,
    master_key: &'a str,
    files: &'a BTreeMap<String, u16>,
}

/// The keychain item document as read, borrowing the encoded master key from the document
/// buffer. No `Debug`: it holds the key text. Every member is required and no other is accepted.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadItem<'a> {
    v: u8,
    #[serde(borrow)]
    master_key: &'a str,
    files: BTreeMap<String, u16>,
}

/// The keychain item held by `document`, its master key decoded straight into a zeroized buffer.
///
/// # Errors
///
/// [`VaultError::CorruptKeychainItem`] when `document` is not a valid vault document: not JSON,
/// another version, a missing or unknown member, or a key that is not standard base64 of exactly
/// 32 bytes.
pub(crate) fn read_keychain_item(document: &SecretDocument) -> Result<KeychainItem, VaultError> {
    let item: ReadItem<'_> =
        serde_json::from_slice(document.bytes()).map_err(|_| VaultError::CorruptKeychainItem)?;
    if item.v != ITEM_VERSION {
        return Err(VaultError::CorruptKeychainItem);
    }
    let mut key = Zeroizing::new([0_u8; 32]);
    let decoded_len = STANDARD
        .decode_slice(item.master_key, key.as_mut_slice())
        .map_err(|_| VaultError::CorruptKeychainItem)?;
    if decoded_len != key.len() {
        return Err(VaultError::CorruptKeychainItem);
    }
    Ok(KeychainItem {
        master_key: MasterKey::new(key),
        files: item.files,
    })
}

/// The keychain item document that holds `item`, every copy of the key text in a zeroized buffer.
///
/// The document is serialized twice: first into [`ByteCount`] to measure its exact length, then
/// into a zeroized buffer allocated once at that length and written through `&mut [u8]`, which
/// copies into the slice and can never grow it. A buffer that grows reallocates and leaves the
/// shorter copy of the key text in freed memory, out of reach of zeroization (CWE-244).
///
/// # Errors
///
/// [`VaultError::CorruptKeychainItem`] when the document cannot be encoded, its buffer cannot be
/// reserved, or the second pass does not fill the buffer exactly; nothing is returned then.
pub(crate) fn write_keychain_item(item: &KeychainItem) -> Result<SecretDocument, VaultError> {
    let mut encoded_key = Zeroizing::new([0_u8; ENCODED_KEY_LEN]);
    let encoded_len = STANDARD
        .encode_slice(item.master_key.bytes(), encoded_key.as_mut_slice())
        .map_err(|_| VaultError::CorruptKeychainItem)?;
    let key_text = encoded_key
        .get(..encoded_len)
        .and_then(|text| std::str::from_utf8(text).ok())
        .ok_or(VaultError::CorruptKeychainItem)?;
    let written = WrittenItem {
        v: ITEM_VERSION,
        master_key: key_text,
        files: &item.files,
    };
    let mut count = ByteCount(0);
    serde_json::to_writer(&mut count, &written).map_err(|_| VaultError::CorruptKeychainItem)?;
    let mut document = Zeroizing::new(Vec::new());
    document
        .try_reserve_exact(count.0)
        .map_err(|_| VaultError::CorruptKeychainItem)?;
    document.resize(count.0, 0);
    let mut unwritten: &mut [u8] = document.as_mut_slice();
    serde_json::to_writer(&mut unwritten, &written).map_err(|_| VaultError::CorruptKeychainItem)?;
    if !unwritten.is_empty() {
        return Err(VaultError::CorruptKeychainItem);
    }
    Ok(SecretDocument::new(document))
}
