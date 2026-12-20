// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{Clock, Digest, Role, SignatureAlgorithm, TrustRoot};

use super::ReleaseCheck;
use super::release_manifest_extraction::release_manifest_envelope;
use crate::domain::{
    ReleaseManifest, TimestampDocument, UpdaterError, VerifiedUpdate, require_binding,
    require_fresh, require_newer, require_offer_match, require_root_fresh, running_target,
};

/// Verifies the release manifest and timestamp of `check` against the trusted `primary` root and
/// matches them with the running platform, the running version and the updater plugin's offer.
/// The clock is read once: every expiry of the check is judged at that time.
///
/// # Errors
///
/// The [`UpdaterError`] of the first stage that refuses, the trusted root's expiry first.
pub fn verify_release(
    primary: &TrustRoot,
    check: &ReleaseCheck<'_>,
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
    clock: &dyn Clock,
) -> Result<VerifiedUpdate, UpdaterError> {
    let now = clock.now();
    require_root_fresh(primary.root(), now)?;
    let manifest_envelope = release_manifest_envelope(check.response)?;
    let manifest_verified = primary.verify_for(Role::Release, &manifest_envelope, algorithms)?;
    let manifest = ReleaseManifest::parse(manifest_verified.payload())?;
    let timestamp_envelope = check.timestamp.ok_or(UpdaterError::TimestampMissing)?;
    let timestamp_verified = primary.verify_for(Role::Timestamp, timestamp_envelope, algorithms)?;
    let timestamp = TimestampDocument::parse(timestamp_verified.payload())?;
    require_binding(manifest_verified.payload(), &manifest, &timestamp, digest)?;
    require_fresh(&manifest, &timestamp, now)?;
    require_newer(manifest.version(), check.running_version)?;
    let target = running_target(&manifest, check.running_target)?;
    require_offer_match(
        target,
        manifest.version(),
        check.offered_url,
        check.offered_version,
    )?;
    Ok(VerifiedUpdate::new(&manifest, target))
}
