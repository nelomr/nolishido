// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use url::Url;

use super::shown_notes::shown_notes;
use super::{ReleaseManifest, ReleaseTarget, ReleaseVersion};

/// An update whose release manifest and timestamp passed every stage of the check; built only by
/// the verification pipeline. It carries the running target's artifact (url, SHA-256, size) and
/// the manifest's version, minisign public key and notes.
#[derive(Debug)]
#[non_exhaustive]
pub struct VerifiedUpdate {
    url: Url,
    sha256: [u8; 32],
    size: u64,
    version: ReleaseVersion,
    minisign_public_key: String,
    notes: Option<String>,
}

impl VerifiedUpdate {
    /// The update to `target`, the running platform's target of the verified `manifest`.
    pub(crate) fn new(manifest: &ReleaseManifest, target: &ReleaseTarget) -> Self {
        Self {
            url: target.url().clone(),
            sha256: target.sha256(),
            size: target.size(),
            version: manifest.version().clone(),
            minisign_public_key: manifest.minisign_public_key().to_owned(),
            notes: manifest.notes().map(shown_notes),
        }
    }

    /// The HTTPS url of the running target's artifact.
    #[must_use]
    pub fn url(&self) -> &Url {
        &self.url
    }

    /// The SHA-256 of the running target's artifact.
    #[must_use]
    pub fn sha256(&self) -> [u8; 32] {
        self.sha256
    }

    /// The byte length of the running target's artifact.
    #[must_use]
    pub fn size(&self) -> u64 {
        self.size
    }

    /// The release version.
    #[must_use]
    pub fn version(&self) -> &ReleaseVersion {
        &self.version
    }

    /// The minisign public key the updater plugin checks the artifact signature with.
    #[must_use]
    pub fn minisign_public_key(&self) -> &str {
        &self.minisign_public_key
    }

    /// The plain-text release notes as they are shown, `None` when the manifest has none. An invisible
    /// character and a white space that is not U+0020 are their code, such as `\u{202e}`. A line feed and a
    /// tab stay, and a carriage return before a line feed is left out. [`ReleaseManifest::notes`] gives
    /// them as signed.
    #[must_use]
    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }
}
