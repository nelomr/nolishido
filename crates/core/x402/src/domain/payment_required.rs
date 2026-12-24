// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;

use super::visible_text::is_visible;
use super::{PaymentRequirements, X402Error};

/// What a server asks with status 402: the resource that has to be paid and the ways to pay for it.
pub struct PaymentRequired {
    resource: String,
    resource_url: String,
    accepts: Vec<PaymentRequirements>,
    extensions: Option<String>,
}

impl PaymentRequired {
    /// The name of the header that carries it, in lower case.
    pub const HEADER: &'static str = "payment-required";

    /// The challenge for `resource_url`, refused when that has a character that is not visible ASCII. `resource`
    /// and `extensions` are the JSON texts received.
    pub(crate) fn checked(
        resource: String,
        resource_url: String,
        accepts: Vec<PaymentRequirements>,
        extensions: Option<String>,
    ) -> Result<Self, X402Error> {
        if !is_visible(&resource_url) {
            return Err(X402Error::MemberRefused);
        }
        Ok(Self {
            resource,
            resource_url,
            accepts,
            extensions,
        })
    }

    /// The resource, with the characters received.
    pub(crate) fn resource(&self) -> &str {
        &self.resource
    }

    /// The extensions, when there are any, with the characters received.
    pub(crate) fn extensions(&self) -> Option<&str> {
        self.extensions.as_deref()
    }

    /// Whether `accepted` is one of the ways to pay of this challenge, and not an equal one of another: the same
    /// place in memory is asked for, since two challenges can have equal entries.
    pub(crate) fn offers(&self, accepted: &PaymentRequirements) -> bool {
        self.accepts
            .iter()
            .any(|entry| std::ptr::eq(entry, accepted))
    }

    /// The address of the resource, with the escapes of JSON read; the message of the payment keeps them. It is not
    /// parsed.
    #[must_use]
    pub fn resource_url(&self) -> &str {
        &self.resource_url
    }

    /// The ways to pay that keep the rules, in the order received. There can be none.
    #[must_use]
    pub fn accepts(&self) -> &[PaymentRequirements] {
        &self.accepts
    }
}

/// Says only how many ways to pay there are: the address can hold what a person asked.
impl fmt::Debug for PaymentRequired {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PaymentRequired")
            .field("accepts", &self.accepts.len())
            .finish_non_exhaustive()
    }
}
