// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Why a message was refused. It holds nothing of what was received or given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum X402Error {
    /// The text is longer than its header may be.
    #[error("the text is over its limit")]
    TooLong,
    /// The text is not base64 of the standard alphabet with its padding.
    #[error("the text is not base64 with its padding")]
    NotBase64,
    /// The text is not one JSON object in UTF-8, an object in it repeats a name, or it has 128 levels or more, a
    /// number out of range or half of a surrogate pair.
    #[error("the text is not one JSON object with no repeated name")]
    NotPlainJson,
    /// The version of the message is not the number 2, written `2`.
    #[error("the message is not of version 2 of the protocol")]
    OtherVersion,
    /// A member that the message must have is missing or has a value that its rule refuses, or an object uses a name
    /// that the reader of JSON keeps for itself.
    #[error("a member is missing or breaks its rule")]
    MemberRefused,
    /// The way to pay that was chosen is not one of the challenge that it was given with.
    #[error("the way to pay is not one of the challenge")]
    NotOffered,
}
