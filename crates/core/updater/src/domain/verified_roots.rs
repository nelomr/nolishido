// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{TrustRoots, VerifiedRoot};

/// The trust roots in force and the versions of the primary root that were in force before. Only
/// the updater makes one.
#[derive(Debug, Clone)]
pub struct VerifiedRoots {
    trust_roots: TrustRoots,
    earlier_roots: Vec<VerifiedRoot>,
}

impl VerifiedRoots {
    /// `trust_roots` in force after `earlier_roots`, oldest first.
    pub(crate) fn new(trust_roots: TrustRoots, earlier_roots: Vec<VerifiedRoot>) -> Self {
        Self {
            trust_roots,
            earlier_roots,
        }
    }

    /// The trust roots in force.
    #[must_use]
    pub fn trust_roots(&self) -> &TrustRoots {
        &self.trust_roots
    }

    /// Oldest first, none when the embedded root is in force.
    #[must_use]
    pub fn earlier_roots(&self) -> &[VerifiedRoot] {
        &self.earlier_roots
    }
}
