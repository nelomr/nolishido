// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{Clock, Digest, Role, SignatureAlgorithm, TrustRoot};

use super::ReleaseCheck;
use super::release_manifest_extraction::release_manifest_envelope;
use crate::domain::{
    ReleaseManifest, ReleaseVersion, TimestampDocument, UpdaterError, VerifiedRelease,
    VerifiedUpdate, require_binding, require_fresh, require_newer, require_not_older,
    require_root_fresh, running_target,
};

/// Verifies the release manifest and timestamp of `check` against the trusted `primary` root,
/// and that the release is not older than the running version or the kept one. The release carries
/// the update it is for the running platform, if any.
///
/// It does not look at what the plugin offers: before installing, compare the url and the version
/// offered with those of the [`VerifiedUpdate`].
///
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
) -> Result<VerifiedRelease, UpdaterError> {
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
    let kept = kept_version(primary, check.kept_manifest, algorithms);
    require_not_older(manifest.version(), kept.as_ref(), check.running_version)?;
    let update = require_newer(manifest.version(), check.running_version)
        .and_then(|()| running_target(&manifest, check.running_target))
        .map(|target| VerifiedUpdate::new(&manifest, target));
    Ok(VerifiedRelease::new(manifest_envelope, update))
}

/// The version of the release manifest that `kept_manifest` carries, `None` when there is none or
/// the current `release` keys of `primary` do not verify it. Its expiry is not looked at.
fn kept_version(
    primary: &TrustRoot,
    kept_manifest: Option<&[u8]>,
    algorithms: &[&dyn SignatureAlgorithm],
) -> Option<ReleaseVersion> {
    let verified = primary
        .verify_for(Role::Release, kept_manifest?, algorithms)
        .ok()?;
    let manifest = ReleaseManifest::parse(verified.payload()).ok()?;
    Some(manifest.version().clone())
}
