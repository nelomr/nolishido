// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Install step 1a (G45): the pair of acquired metadata is bound to a trust root of the list.

use nolishido_trust::{TrustError, TrustRoot, TrustRootId, TrustRoots};

use super::PackError;

/// The trust root of `trust_roots` whose trust root id is `id`, walking the list in order.
///
/// # Errors
///
/// [`PackError::Trust`] with [`TrustError::TrustRootNotListed`] when no listed trust root has
/// the id `id`.
pub(crate) fn listed_trust_root<'a>(
    trust_roots: &'a TrustRoots,
    id: &TrustRootId,
) -> Result<&'a TrustRoot, PackError> {
    trust_roots
        .roots()
        .find(|listed| listed.root().id() == id)
        .ok_or(PackError::Trust(TrustError::TrustRootNotListed))
}
