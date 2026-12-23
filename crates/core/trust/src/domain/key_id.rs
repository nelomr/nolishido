// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::DigestUnavailable;
use super::lowercase_hex::{lowercase_hex, sha256_from_lowercase_hex};
use crate::ports::Digest;

/// The domain separation label that opens the key id input.
const KEY_ID_LABEL: &[u8] = b"nolishido-key-id-v1";

/// A key id: the lowercase-hex string that names an Ed25519 + ML-DSA-65 key pair.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyId(String);

impl KeyId {
    /// Wraps `id` as given, with no format check.
    #[must_use]
    pub fn new(id: String) -> Self {
        Self(id)
    }

    /// The key id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Computes the key id of the raw public key pair (`ed25519`, `ml_dsa_65`) through `digest`:
    /// the lowercase hex of the SHA-256 of the label `nolishido-key-id-v1` followed by each key
    /// prefixed with its byte length as a big-endian `u64`, Ed25519 first.
    ///
    /// # Errors
    ///
    /// [`DigestUnavailable`] when `digest` cannot compute the SHA-256.
    pub fn compute(
        ed25519: &[u8],
        ml_dsa_65: &[u8],
        digest: &dyn Digest,
    ) -> Result<KeyId, DigestUnavailable> {
        let mut input = KEY_ID_LABEL.to_vec();
        for key in [ed25519, ml_dsa_65] {
            input.extend_from_slice(&(key.len() as u64).to_be_bytes());
            input.extend_from_slice(key);
        }
        Ok(Self(lowercase_hex(&digest.sha256(&input)?)))
    }

    /// The raw 32-byte SHA-256 digest this key id is the lowercase hex of, `None` when the id is
    /// not exactly 64 lowercase hex digits (an id given to [`KeyId::new`] is not checked).
    pub(crate) fn sha256(&self) -> Option<[u8; 32]> {
        sha256_from_lowercase_hex(&self.0)
    }
}
