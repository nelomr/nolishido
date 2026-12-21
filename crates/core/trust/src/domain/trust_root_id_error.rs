// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{DigestUnavailable, MalformedReason, TrustError};

/// Why a trust root id cannot be computed or read.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum TrustRootIdError {
    /// A `root` key id is not 64 lowercase hex digits, so it names no SHA-256 digest.
    #[error("a root key id is not 64 lowercase hex digits")]
    MalformedKeyId,
    /// Fingerprint text read as a trust root id is not 64 lowercase hex digits.
    #[error("a trust root id is not 64 lowercase hex digits")]
    MalformedTrustRootId,
    /// The `Digest` port could not compute the SHA-256.
    #[error(transparent)]
    DigestUnavailable(#[from] DigestUnavailable),
}

impl From<TrustRootIdError> for TrustError {
    /// A key id not of the computed form declares another key id than its public keys give; the
    /// verifier checks every declared key id first, so it never reaches the root id computation.
    /// Fingerprint text that is not a trust root id is malformed input; the verifier never reads
    /// one.
    fn from(error: TrustRootIdError) -> Self {
        match error {
            TrustRootIdError::MalformedKeyId => TrustError::KeyIdMismatch,
            TrustRootIdError::MalformedTrustRootId => TrustError::Malformed(MalformedReason::Shape),
            TrustRootIdError::DigestUnavailable(_) => TrustError::DigestUnavailable,
        }
    }
}
