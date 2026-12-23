// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// A bare pack id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PackId(String);

impl PackId {
    /// Wraps `id` as given; no format check.
    #[must_use]
    pub fn new(id: String) -> Self {
        Self(id)
    }

    /// The pack id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
