// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{MetadataKind, PackId, TrustRootId};

/// The `SeenVersions` key: a metadata kind of a trust root, or a full pack id of a trust root.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VersionedItem {
    Metadata {
        root: TrustRootId,
        kind: MetadataKind,
    },
    Pack {
        root: TrustRootId,
        pack: PackId,
    },
}
