// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use url::Url;

use super::release_location::is_release_url_scheme;

/// The artifact of one target: its HTTPS url, SHA-256 and size in bytes.
#[derive(Debug)]
#[non_exhaustive]
pub struct ReleaseTarget {
    url: Url,
    sha256: [u8; 32],
    size: u64,
}

impl ReleaseTarget {
    /// The target whose artifact is at `url`, hashes to `sha256` and is `size` bytes long, `None`
    /// when `url` is not an absolute HTTPS url with a host and no user information or `size`
    /// is 0. Under `cfg(test)` or the end-to-end test cfg, `http` to a literal loopback host is
    /// accepted too.
    pub(crate) fn new(url: &str, sha256: [u8; 32], size: u64) -> Option<Self> {
        let url = Url::parse(url).ok().filter(is_artifact_location)?;
        (size > 0).then_some(Self { url, sha256, size })
    }

    /// The HTTPS url of the artifact.
    #[must_use]
    pub fn url(&self) -> &Url {
        &self.url
    }

    /// The SHA-256 of the artifact.
    #[must_use]
    pub fn sha256(&self) -> [u8; 32] {
        self.sha256
    }

    /// The byte length of the artifact.
    #[must_use]
    pub fn size(&self) -> u64 {
        self.size
    }
}

/// Whether `url` has a release url scheme and host, and neither a username nor a password.
fn is_artifact_location(url: &Url) -> bool {
    is_release_url_scheme(url) && url.username().is_empty() && url.password().is_none()
}
