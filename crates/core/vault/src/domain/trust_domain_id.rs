// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The scope of one master key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrustDomainId(String);

impl TrustDomainId {
    /// Wraps `id` as given, with no format check.
    #[must_use]
    pub fn new(id: String) -> Self {
        Self(id)
    }

    /// The id text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
