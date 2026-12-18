// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{PublisherId, TrustRootId};

/// A full publisher id: the id of the trust root that lists the publisher plus its bare id, so
/// equal publisher ids under two trust roots are distinct.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FullPublisherId {
    root: TrustRootId,
    id: PublisherId,
}

impl FullPublisherId {
    /// Pairs the trust root id `root` with the bare publisher id `id`.
    pub(crate) fn new(root: TrustRootId, id: PublisherId) -> Self {
        Self { root, id }
    }

    /// The id of the trust root that lists the publisher.
    #[must_use]
    pub fn root(&self) -> &TrustRootId {
        &self.root
    }

    /// The bare publisher id, unique only within its trust root.
    #[must_use]
    pub fn id(&self) -> &PublisherId {
        &self.id
    }
}
