// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// A signature algorithm id; the wire ids are `ed25519` and `ml-dsa-65`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AlgorithmId {
    Ed25519,
    MlDsa65,
}

impl AlgorithmId {
    /// The algorithm a wire id names, `None` for an id this build does not know.
    #[must_use]
    pub fn from_wire_id(wire_id: &str) -> Option<Self> {
        match wire_id {
            "ed25519" => Some(Self::Ed25519),
            "ml-dsa-65" => Some(Self::MlDsa65),
            _ => None,
        }
    }
}
