// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;

use nolishido_trust::Timestamp;

use super::{ReleaseTarget, ReleaseVersion, TargetKey};

/// The release manifest payload: the version, its targets, the minisign public key, optional notes,
/// the publication time and the expiry.
#[derive(Debug)]
#[non_exhaustive]
pub struct ReleaseManifest {
    version: ReleaseVersion,
    targets: BTreeMap<TargetKey, ReleaseTarget>,
    minisign_public_key: String,
    notes: Option<String>,
    published_at: Timestamp,
    expires_at: Timestamp,
}

impl ReleaseManifest {
    /// The release manifest of `version` listing `targets`, without notes; `None` when `targets`
    /// is empty or `minisign_public_key` is the empty string.
    pub(crate) fn new(
        version: ReleaseVersion,
        targets: BTreeMap<TargetKey, ReleaseTarget>,
        minisign_public_key: String,
        published_at: Timestamp,
        expires_at: Timestamp,
    ) -> Option<Self> {
        (!targets.is_empty() && !minisign_public_key.is_empty()).then_some(Self {
            version,
            targets,
            minisign_public_key,
            notes: None,
            published_at,
            expires_at,
        })
    }

    /// This release manifest carrying `notes`, its plain-text release notes.
    pub(crate) fn with_notes(self, notes: Option<String>) -> Self {
        Self { notes, ..self }
    }

    /// The release version.
    #[must_use]
    pub fn version(&self) -> &ReleaseVersion {
        &self.version
    }

    /// The target listed as `key`, `None` when the manifest does not list it.
    #[must_use]
    pub fn target(&self, key: &TargetKey) -> Option<&ReleaseTarget> {
        self.targets.get(key)
    }

    /// The minisign public key, as `tauri signer generate` prints it.
    #[must_use]
    pub fn minisign_public_key(&self) -> &str {
        &self.minisign_public_key
    }

    /// The plain-text release notes, `None` when the manifest has none.
    #[must_use]
    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }

    /// When the release script signed the manifest.
    #[must_use]
    pub fn published_at(&self) -> Timestamp {
        self.published_at
    }

    /// When the release manifest expires.
    #[must_use]
    pub fn expires_at(&self) -> Timestamp {
        self.expires_at
    }
}
