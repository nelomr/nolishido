// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// An API host a publisher's packs may call.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ApiHost(String);

impl ApiHost {
    /// Wraps `host` as given; no format check in group 6.
    #[must_use]
    pub fn new(host: String) -> Self {
        Self(host)
    }
}
