// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// A key id: the lowercase-hex string that names an Ed25519 + ML-DSA-65 key pair.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyId(String);

impl KeyId {
    /// Wraps `id` as given; no format check in group 4.
    #[must_use]
    pub fn new(id: String) -> Self {
        Self(id)
    }
}
