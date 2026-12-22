// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{KeyId, MetadataKind, PackId, TrustRootId};

/// What the `SeenVersions` port keeps a version of: a metadata kind of a trust root under one key
/// that signed it, or a full pack id of a trust root, whoever signed it or under one key that signed
/// it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VersionedItem {
    /// A list or index accepted under `root`, signed by `key`.
    Metadata {
        root: TrustRootId,
        kind: MetadataKind,
        key: KeyId,
    },
    /// A pack accepted at any time, whoever signed it.
    Pack { root: TrustRootId, pack: PackId },
    /// A pack accepted with a signature of `key`.
    SignedPack {
        root: TrustRootId,
        pack: PackId,
        key: KeyId,
    },
}
