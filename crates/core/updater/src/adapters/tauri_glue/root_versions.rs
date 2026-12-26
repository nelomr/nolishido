// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a test looks at in verified roots: which versions they are.

use crate::domain::VerifiedRoots;

/// The version in force and those before it, in the order given.
pub(super) type RootVersions = (u64, Vec<u64>);

/// The versions of `roots`.
pub(super) fn root_versions(roots: &VerifiedRoots) -> RootVersions {
    let earlier = roots.earlier_roots().iter();
    (
        roots.trust_roots().primary().root().version().get(),
        earlier.map(|root| root.version().get()).collect(),
    )
}
