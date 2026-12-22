// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{Role, TrustError};

/// The metadata files that anti-rollback and the embedded minimums cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MetadataKind {
    Root,
    PublishersList,
    RegistryIndex,
}

impl MetadataKind {
    /// The most bytes an envelope of this kind may have.
    #[must_use]
    pub const fn byte_limit(self) -> usize {
        match self {
            Self::Root => 1_048_576,
            Self::PublishersList | Self::RegistryIndex => 8_388_608,
        }
    }

    /// The role whose keys sign metadata of this kind.
    pub(crate) fn role(self) -> Role {
        match self {
            Self::Root => Role::Root,
            Self::PublishersList => Role::Publishers,
            Self::RegistryIndex => Role::Registry,
        }
    }

    /// Accepts an envelope of `length` bytes up to the limit of this kind, the limit included.
    ///
    /// # Errors
    ///
    /// [`TrustError::Oversized`] when `length` is over the limit of this kind.
    pub(crate) fn require_within_limit(self, length: usize) -> Result<(), TrustError> {
        if length > self.byte_limit() {
            Err(TrustError::Oversized(self))
        } else {
            Ok(())
        }
    }
}
