// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// How much of an answer a profile shows.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// `minimal`.
    Minimal,
    /// `balanced`.
    Balanced,
    /// `extended`.
    Extended,
}

impl Mode {
    /// The mode that a catalog writes as `name`; nothing for another text.
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "minimal" => Some(Self::Minimal),
            "balanced" => Some(Self::Balanced),
            "extended" => Some(Self::Extended),
            _ => None,
        }
    }
}
