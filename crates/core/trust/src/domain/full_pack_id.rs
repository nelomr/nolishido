// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{PackId, TrustRootId};

/// A full pack id: the id of the trust root whose registry index lists the pack plus its bare id,
/// so equal pack ids under two trust roots are distinct.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FullPackId {
    root: TrustRootId,
    id: PackId,
}

impl FullPackId {
    /// Pairs the trust root id `root` with the bare pack id `id`.
    pub(crate) fn new(root: TrustRootId, id: PackId) -> Self {
        Self { root, id }
    }

    /// The id of the trust root whose registry index lists the pack.
    #[must_use]
    pub fn root(&self) -> &TrustRootId {
        &self.root
    }

    /// The bare pack id, unique only within its trust root.
    #[must_use]
    pub fn id(&self) -> &PackId {
        &self.id
    }
}
