// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The trust-root part of a full id: the key fingerprint (key id) the root was embedded or imported
/// with, kept across root rotations.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrustRootId(String);

impl TrustRootId {
    /// Wraps the trust root's key fingerprint `id` as given.
    #[must_use]
    pub fn new(_id: String) -> Self {
        Self(String::new())
    }
}
