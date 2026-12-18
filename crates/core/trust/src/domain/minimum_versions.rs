// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::Version;

/// The embedded minimum versions of the publishers list and the registry index; `None`: no minimum.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MinimumVersions {
    publishers_list: Option<Version>,
    registry_index: Option<Version>,
}

impl MinimumVersions {
    /// The embedded minimums the composition root passes in.
    #[must_use]
    pub fn new(publishers_list: Option<Version>, registry_index: Option<Version>) -> Self {
        Self {
            publishers_list,
            registry_index,
        }
    }

    /// The embedded minimum of the publishers list.
    pub(crate) fn publishers_list(&self) -> Option<Version> {
        self.publishers_list
    }

    /// The embedded minimum of the registry index.
    pub(crate) fn registry_index(&self) -> Option<Version> {
        self.registry_index
    }
}
