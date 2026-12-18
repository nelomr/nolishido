// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use url::Url;

use super::TrustError;

/// A registry location: an HTTPS URL with a host and no user information.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpsUrl(Url);

impl HttpsUrl {
    /// Parses `input` as a registry location.
    ///
    /// # Errors
    ///
    /// [`TrustError::RegistryUrlNotHttps`] when `input` is not an absolute URL, its scheme is not
    /// `https` (compared after the parser lower-cases it), it has no host, or it carries user
    /// information.
    pub(crate) fn parse(input: &str) -> Result<Self, TrustError> {
        Url::parse(input)
            .ok()
            .filter(is_registry_location)
            .map(Self)
            .ok_or(TrustError::RegistryUrlNotHttps)
    }

    /// The registry location in its canonical serialization per the WHATWG URL Standard (the `url`
    /// crate's `Url::as_str`), so an upper-case scheme reads back lower-case.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

/// Whether `url` has the `https` scheme, a host, and neither a username nor a password.
fn is_registry_location(url: &Url) -> bool {
    url.scheme() == "https"
        && url.has_host()
        && url.username().is_empty()
        && url.password().is_none()
}
