// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The list of trust roots seen as each listed root's id, kind and version, and the rotation of a
//! listed trust root in it with both fake algorithms.

use nolishido_trust::{
    AwsLcSha256, RootKind, TrustError, TrustRoot, TrustRootId, TrustRoots, Version,
};

use crate::root_payload::with_fake_algorithms;

/// A listed trust root as its id, kind and root metadata version.
pub type Listed = (TrustRootId, RootKind, Version);

/// `trust_root` as its id, kind and root metadata version.
fn listed_root(trust_root: &TrustRoot) -> Listed {
    (
        trust_root.root().id().clone(),
        trust_root.kind(),
        trust_root.root().version(),
    )
}

/// Each trust root of `trust_roots`, in order, as its id, kind and root metadata version.
pub fn listed_versions(trust_roots: &TrustRoots) -> Vec<Listed> {
    trust_roots.roots().map(listed_root).collect()
}

/// Rotates the trust root listed in `trust_roots` with the id `id` to the root metadata that
/// `envelope` carries, with both fake algorithms, giving the rotated root's id, kind and version.
pub fn rotate_in_list(
    trust_roots: &mut TrustRoots,
    id: &TrustRootId,
    envelope: &str,
) -> Result<Listed, TrustError> {
    with_fake_algorithms(|algorithms| {
        trust_roots
            .rotate(id, envelope.as_bytes(), algorithms, &AwsLcSha256)
            .map(listed_root)
    })
}
