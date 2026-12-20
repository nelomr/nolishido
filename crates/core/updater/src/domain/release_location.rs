// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use url::Url;

#[cfg(test)]
mod tests;

/// The location the app publishes its releases under: `https` only; `http` only to the literal
/// loopback hosts `127.0.0.1` and `[::1]` under `cfg(test)` or the end-to-end test cfg
/// `nolishido_updater_e2e`; no userinfo, query or fragment, and a path ending with `/`, so that
/// every release path joins under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseLocation {
    base: Url,
}

impl ReleaseLocation {
    /// Parses `text` as a release location, `None` when it is not one; each caller maps `None` to
    /// its own refusal.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let base = Url::parse(text).ok()?;
        let accepted = is_release_url_scheme(&base)
            && base.username().is_empty()
            && base.password().is_none()
            && base.query().is_none()
            && base.fragment().is_none()
            && base.path().ends_with('/');
        accepted.then_some(Self { base })
    }

    /// The url of `path` under this location (`root/<N>.json`, `app/timestamp.json`,
    /// `app/latest.json`), `None` when `path` does not stay under it.
    #[must_use]
    pub fn url(&self, path: &str) -> Option<Url> {
        let joined = self.base.join(path).ok()?;
        let stays_under = joined.scheme() == self.base.scheme()
            && joined.host() == self.base.host()
            && joined.port() == self.base.port()
            && joined.path().starts_with(self.base.path());
        stays_under.then_some(joined)
    }
}

/// Whether `url` has a scheme and host releases are fetched over: `https` with a host, or `http` to
/// a literal loopback host under `cfg(test)` or the end-to-end test cfg `nolishido_updater_e2e`.
/// The release location and every manifest target url follow it.
pub(crate) fn is_release_url_scheme(url: &Url) -> bool {
    match url.scheme() {
        "https" => url.has_host(),
        "http" => cfg!(any(test, nolishido_updater_e2e)) && is_literal_loopback(url),
        _ => false,
    }
}

/// Whether the host of `url` is the literal loopback address `127.0.0.1` or `[::1]`; `localhost`
/// and the other `127/8` addresses are not.
fn is_literal_loopback(url: &Url) -> bool {
    matches!(url.host_str(), Some("127.0.0.1" | "[::1]"))
}
