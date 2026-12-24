// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::visible_text::is_visible;
use super::{PaymentRequirements, X402Error};

/// What a server asks with status 402: the resource that has to be paid and the ways to pay for it.
#[derive(Debug)]
pub struct PaymentRequired {
    resource_url: String,
    accepts: Vec<PaymentRequirements>,
}

impl PaymentRequired {
    /// The name of the header that carries it, in lower case.
    pub const HEADER: &'static str = "payment-required";

    /// The challenge for `resource_url`, refused when that has a character that is not visible ASCII.
    pub(crate) fn new(
        resource_url: String,
        accepts: Vec<PaymentRequirements>,
    ) -> Result<Self, X402Error> {
        if !is_visible(&resource_url) {
            return Err(X402Error::MemberRefused);
        }
        Ok(Self {
            resource_url,
            accepts,
        })
    }

    /// The address of the resource, as the server wrote it. It is not parsed.
    #[must_use]
    pub fn resource_url(&self) -> &str {
        &self.resource_url
    }

    /// The ways to pay that can be read, in the order received. There can be none.
    #[must_use]
    pub fn accepts(&self) -> &[PaymentRequirements] {
        &self.accepts
    }
}
