// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! One step of the root chain: the primary root rotated to the next root metadata version.

use nolishido_trust::{Digest, SignatureAlgorithm, TrustError, TrustRoots, VerifiedRoot};

/// Rotates the primary root of `roots` to the root metadata N+1 that `envelope` carries, with
/// `TrustRoots::rotate` and the primary root's trust root id, and gives the root that it replaced;
/// a refused rotation leaves `roots` unchanged.
///
/// # Errors
///
/// Every refusal of `TrustRoots::rotate` for the primary root.
pub(super) fn rotate_primary(
    roots: &mut TrustRoots,
    envelope: &[u8],
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) -> Result<VerifiedRoot, TrustError> {
    let replaced = roots.primary().root().clone();
    roots.rotate(replaced.id(), envelope, algorithms, digest)?;
    Ok(replaced)
}
