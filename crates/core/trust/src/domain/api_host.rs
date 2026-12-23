// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// An API host a publisher's packs may call.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ApiHost(String);

impl ApiHost {
    /// Wraps `host` as given, with no format check.
    #[must_use]
    pub fn new(host: String) -> Self {
        Self(host)
    }

    /// The host as text, as it was given.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
