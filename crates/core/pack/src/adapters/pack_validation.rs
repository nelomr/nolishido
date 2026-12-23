// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::num::NonZeroU32;

use nolishido_trust::{
    Digest, KeyId, MalformedReason, RoleKey, RoleKeys, SignatureAlgorithm, TrustError,
};

use super::pack_verification::verified_pack;
use crate::domain::PackError;

/// The raw public keys of one publisher key.
#[derive(Debug, Clone, Copy)]
pub struct PublisherKeyPair<'a> {
    ed25519: &'a [u8],
    ml_dsa_65: &'a [u8],
}

impl<'a> PublisherKeyPair<'a> {
    /// The pair of `ed25519` and `ml_dsa_65`, raw public keys in that order. The two have the same type:
    /// swapped, they are another key, whose id no signature names, so the pack is refused.
    #[must_use]
    pub fn new(ed25519: &'a [u8], ml_dsa_65: &'a [u8]) -> Self {
        Self { ed25519, ml_dsa_65 }
    }
}

/// Validates a pack envelope against the publisher's raw public keys, with no registry or
/// publishers metadata: each key id is computed through the `Digest` port, then the keys and the
/// threshold become the publisher's `RoleKeys` and the envelope is verified against them, with no
/// record to compare, and it does not judge the modules the pack requires. The wasm export and the native
/// golden refusal runner call this one function, so both sides run the same checks.
///
/// # Errors
///
/// [`PackError::Trust`] with [`TrustError::Malformed`] (`Shape`) when `threshold` is 0, with
/// [`TrustError::DigestUnavailable`] when a key id cannot be computed; otherwise the errors of
/// [`verify_pack`](super::verify_pack) that need neither a record nor the modules of a build.
pub fn validate_pack(
    envelope: &[u8],
    publisher_keys: &[PublisherKeyPair<'_>],
    threshold: u32,
    digest: &dyn Digest,
    algorithms: &[&dyn SignatureAlgorithm],
) -> Result<(), PackError> {
    let threshold = NonZeroU32::new(threshold).ok_or(PackError::Trust(TrustError::Malformed(
        MalformedReason::Shape,
    )))?;
    let keys = publisher_keys
        .iter()
        .map(|pair| role_key(pair, digest))
        .collect::<Result<Vec<_>, _>>()?;
    verified_pack(envelope, &RoleKeys::new(keys, threshold), algorithms).map(|_| ())
}

/// The role key of a raw pair, its key id computed through `digest`.
fn role_key(pair: &PublisherKeyPair<'_>, digest: &dyn Digest) -> Result<RoleKey, PackError> {
    let id = KeyId::compute(pair.ed25519, pair.ml_dsa_65, digest)
        .map_err(|_| PackError::Trust(TrustError::DigestUnavailable))?;
    Ok(RoleKey::new(
        id,
        pair.ed25519.to_vec(),
        pair.ml_dsa_65.to_vec(),
    ))
}
