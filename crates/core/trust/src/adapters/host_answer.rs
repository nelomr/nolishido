// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The rule that turns what the injected host answered into the result of a port (fail closed).

use crate::domain::DigestUnavailable;

/// What the injected host answered, as the wasm adapter reads it from the JavaScript value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostAnswer {
    /// The call threw: the function or the host is missing, or the function threw.
    Thrown,
    /// A primitive boolean.
    Boolean(bool),
    /// The bytes of a `Uint8Array` (a Node `Buffer` included), of any length.
    Bytes(Vec<u8>),
    /// Any other value: a promise, a string, a number, a `Boolean` object, a plain array, ...
    Other,
}

/// `true` only for `HostAnswer::Boolean(true)`.
#[must_use]
pub fn host_signature_is_valid(answer: &HostAnswer) -> bool {
    matches!(answer, HostAnswer::Boolean(true))
}

/// The digest only for `HostAnswer::Bytes` of exactly 32 bytes; anything else is
/// `DigestUnavailable`.
///
/// # Errors
///
/// [`DigestUnavailable`] when the answer is not a `Uint8Array` of exactly 32 bytes.
pub fn host_digest(answer: HostAnswer) -> Result<[u8; 32], DigestUnavailable> {
    match answer {
        HostAnswer::Bytes(bytes) => bytes.try_into().map_err(|_| DigestUnavailable),
        HostAnswer::Thrown | HostAnswer::Boolean(_) | HostAnswer::Other => Err(DigestUnavailable),
    }
}
