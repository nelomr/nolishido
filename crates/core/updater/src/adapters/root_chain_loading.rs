// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{Digest, SignatureAlgorithm, TrustError, TrustRoots, verify_root};

use super::primary_root_rotation::rotate_primary;
use super::root_chain_json::chain_envelopes;
use crate::domain::UpdaterError;
use crate::ports::RootChainFile;

/// The trusted roots from the `embedded` root envelope and the chain file, with the chain envelopes
/// accepted after the embedded root (empty when the file is absent or ignored).
///
/// Loading is all-or-nothing: a chain file that cannot be read,
/// is malformed or holds an envelope that fails to rotate is ignored, and the embedded root is kept.
///
/// # Errors
///
/// [`UpdaterError::Trust`] when the embedded root fails to verify.
pub fn load_trust_roots(
    embedded: &[u8],
    chain_file: &dyn RootChainFile,
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) -> Result<(TrustRoots, Vec<Vec<u8>>), UpdaterError> {
    let mut roots = embedded_trust_roots(embedded, algorithms, digest)?;
    let chain = read_chain(chain_file).unwrap_or_default();
    if rotate_through(&mut roots, &chain, algorithms, digest).is_ok() {
        return Ok((roots, chain));
    }
    let embedded_only = embedded_trust_roots(embedded, algorithms, digest)?;
    Ok((embedded_only, Vec::new()))
}

/// The trust roots holding the verified `embedded` root as primary root.
///
/// # Errors
///
/// Every refusal of `verify_root` and `TrustRoots::new` for the embedded root.
fn embedded_trust_roots(
    embedded: &[u8],
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) -> Result<TrustRoots, TrustError> {
    TrustRoots::new(verify_root(embedded, algorithms, digest)?)
}

/// The envelopes the chain file holds, an empty chain when there is no file, `None` when the file
/// cannot be read or is malformed.
fn read_chain(chain_file: &dyn RootChainFile) -> Option<Vec<Vec<u8>>> {
    match chain_file.read().ok()? {
        Some(bytes) => chain_envelopes(&bytes),
        None => Some(Vec::new()),
    }
}

/// Rotates the primary root of `roots` through every envelope of `chain`, in order.
///
/// # Errors
///
/// The first refusal of a rotation; the rotations before it stay applied.
fn rotate_through(
    roots: &mut TrustRoots,
    chain: &[Vec<u8>],
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) -> Result<(), TrustError> {
    chain
        .iter()
        .try_for_each(|envelope| rotate_primary(roots, envelope, algorithms, digest))
}
