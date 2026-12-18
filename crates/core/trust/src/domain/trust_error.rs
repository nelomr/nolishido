// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Why an envelope was refused.
#[derive(Debug, thiserror::Error)]
pub enum TrustError {
    /// The envelope is not well formed.
    #[error("envelope refused as malformed")]
    Malformed(MalformedReason),
    /// Fewer distinct keys of the role signed than its threshold.
    #[error("envelope refused: signature threshold not met")]
    ThresholdNotMet,
}

/// What made an envelope malformed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MalformedReason {
    /// Not JSON, or a missing, unknown or wrongly typed member.
    Shape,
    /// A `payload` or `sig` that fails strict base64 decoding.
    Base64,
}
