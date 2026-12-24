// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;

/// The message of a payment that somebody else signed, as the text of its header.
///
/// Whoever has it can spend it until it expires, so it is not for a log.
pub struct PaymentSignature(String);

impl PaymentSignature {
    /// The name of the header that carries it, in lower case.
    pub const HEADER: &'static str = "payment-signature";

    /// The message whose header has the value `header`.
    pub(crate) fn new(header: String) -> Self {
        Self(header)
    }

    /// The value of the header.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Says nothing of the message: whoever has it can spend it.
impl fmt::Debug for PaymentSignature {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PaymentSignature")
            .finish_non_exhaustive()
    }
}
