// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use super::lowercase_hex::{lowercase_hex, sha256_from_lowercase_hex};
use super::{KeyId, TrustError, TrustRootIdError};
use crate::ports::Digest;

/// The domain separation label that opens the root id input.
const ROOT_ID_LABEL: &[u8] = b"nolishido-root-id-v1";

/// The trust-root part of a full id: the out-of-band fingerprint of a trust root, computed from the
/// distinct key ids and the threshold of its `root` role and kept across root rotations. It is a
/// public value, not a capability: holding one grants nothing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrustRootId(String);

impl TrustRootId {
    /// Wraps the trust root's key fingerprint `id` as given.
    #[must_use]
    pub(crate) fn new(id: String) -> Self {
        Self(id)
    }

    /// Reads `text`, fingerprint text such as the one the user typed, as a trust root id.
    ///
    /// # Errors
    ///
    /// [`TrustRootIdError::MalformedTrustRootId`] when `text` is not 64 lowercase hex digits.
    pub fn parse(text: &str) -> Result<TrustRootId, TrustRootIdError> {
        sha256_from_lowercase_hex(text)
            .map(|_| Self::new(text.to_owned()))
            .ok_or(TrustRootIdError::MalformedTrustRootId)
    }

    /// The trust root id as lowercase hex: the fingerprint the app displays.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Accepts `other` only when it is this same trust root id, so an artefact bound to one trust
    /// root is never used with another.
    ///
    /// # Errors
    ///
    /// [`TrustError::RootMismatch`] when `other` is another trust root id.
    pub(crate) fn require_same(&self, other: &TrustRootId) -> Result<(), TrustError> {
        if self == other {
            Ok(())
        } else {
            Err(TrustError::RootMismatch)
        }
    }

    /// Computes the trust root id of the `root` role whose keys have the ids `root_key_ids`, in
    /// any order and possibly repeated, and whose threshold is `threshold`, through `digest`: the
    /// key id itself when there is exactly one distinct key id, otherwise the lowercase hex of the
    /// SHA-256 of the label `nolishido-root-id-v1`, the number of distinct key ids and the
    /// threshold, each as a big-endian `u64`, and the raw 32-byte digest of each distinct key id,
    /// sorted ascending.
    ///
    /// It hashes what it is given: it does not check that `threshold` is at most the number of
    /// distinct key ids, and an empty `root_key_ids` gives the hash of the label, a count of zero
    /// and `threshold`. [`crate::verify_root`] never reaches it with either: the `root` role is
    /// required, and a role with fewer distinct key ids than its threshold is refused first as
    /// [`TrustError::RoleThresholdUnreachable`].
    ///
    /// # Errors
    ///
    /// [`TrustRootIdError::MalformedKeyId`] when a key id is not 64 lowercase hex digits, and
    /// [`TrustRootIdError::DigestUnavailable`] when `digest` cannot compute the SHA-256.
    pub fn compute(
        root_key_ids: &[KeyId],
        threshold: NonZeroU32,
        digest: &dyn Digest,
    ) -> Result<TrustRootId, TrustRootIdError> {
        let distinct: BTreeSet<[u8; 32]> = root_key_ids
            .iter()
            .map(KeyId::sha256)
            .collect::<Option<_>>()
            .ok_or(TrustRootIdError::MalformedKeyId)?;
        match distinct.first() {
            Some(only) if distinct.len() == 1 => Ok(Self::new(lowercase_hex(only))),
            _ => Ok(Self::new(lowercase_hex(
                &digest.sha256(&root_id_input(&distinct, threshold))?,
            ))),
        }
    }
}

/// The root id input: the label, the number of `distinct` key id digests and `threshold`, each as
/// a big-endian `u64`, then each digest in ascending order.
fn root_id_input(distinct: &BTreeSet<[u8; 32]>, threshold: NonZeroU32) -> Vec<u8> {
    let mut input = ROOT_ID_LABEL.to_vec();
    input.extend_from_slice(&(distinct.len() as u64).to_be_bytes());
    input.extend_from_slice(&u64::from(threshold.get()).to_be_bytes());
    for key_id in distinct {
        input.extend_from_slice(key_id);
    }
    input
}
