// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{Digest, SignatureAlgorithm, TrustError, TrustRoots, VerifiedRoot};

use super::primary_root_rotation::rotate_primary;
use crate::domain::{ReleaseSourceError, UpdaterError};
use crate::ports::ReleaseSource;

/// The most root versions one walk rotates through.
const MAX_WALK_STEPS: usize = 64;

/// A root version that a walk rotated to.
pub(super) struct Rotation {
    pub(super) envelope: Vec<u8>,
    pub(super) replaced: VerifiedRoot,
}

/// How a walk ended.
pub(super) enum WalkEnd {
    /// There is no version after the last one trusted.
    NothingNewer,
    /// The next version is published and was refused.
    Refused(TrustError),
    /// The walk took all its steps, so it did not hear whether another version is left.
    StepsSpent,
    /// The release source failed for anything but not found.
    NotFetched,
}

impl WalkEnd {
    /// What the end of the walk means for an update check, which goes on with the last trusted root
    /// unless a version was not fetched.
    ///
    /// # Errors
    ///
    /// [`UpdaterError::ReleaseUnavailable`] when a version was not fetched.
    pub(super) fn for_a_check(&self) -> Result<(), UpdaterError> {
        match self {
            Self::NotFetched => Err(UpdaterError::ReleaseUnavailable),
            Self::NothingNewer | Self::Refused(_) | Self::StepsSpent => Ok(()),
        }
    }
}

/// Walks the published root chain from the trusted primary root of `roots`, rotating through each
/// next version that verifies, and returns the envelopes it rotated through, in order, together with
/// the walk's outcome.
///
/// The walk fetches `root/<N+1>.json`, N being the trusted primary root's version, until not found,
/// a root that fails to verify (the check continues with the last trusted root) or 64 rotations.
/// Rotations already applied stay when a later fetch fails, and their envelopes are returned with
/// the error, so the caller keeps every verified rotation.
///
/// The outcome is [`UpdaterError::ReleaseUnavailable`] when the release source fails for anything
/// but not found.
pub fn walk_root_chain(
    roots: &mut TrustRoots,
    source: &dyn ReleaseSource,
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) -> (Vec<Vec<u8>>, Result<(), UpdaterError>) {
    let (rotations, end) = walk(roots, source, algorithms, digest);
    let envelopes = rotations
        .into_iter()
        .map(|rotation| rotation.envelope)
        .collect();
    (envelopes, end.for_a_check())
}

/// As [`walk_root_chain`], with the root that each rotation replaced and how the walk ended.
pub(super) fn walk(
    roots: &mut TrustRoots,
    source: &dyn ReleaseSource,
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) -> (Vec<Rotation>, WalkEnd) {
    let mut rotations = Vec::new();
    while rotations.len() < MAX_WALK_STEPS {
        match next_rotation(roots, source, algorithms, digest) {
            Ok(rotation) => rotations.push(rotation),
            Err(end) => return (rotations, end),
        }
    }
    (rotations, WalkEnd::StepsSpent)
}

/// Rotates `roots` to the next version that `source` publishes.
///
/// # Errors
///
/// The end of the walk when there is no rotation; `roots` is then unchanged.
fn next_rotation(
    roots: &mut TrustRoots,
    source: &dyn ReleaseSource,
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) -> Result<Rotation, WalkEnd> {
    let envelope = next_root_envelope(roots, source)
        .map_err(|_| WalkEnd::NotFetched)?
        .ok_or(WalkEnd::NothingNewer)?;
    let replaced =
        rotate_primary(roots, &envelope, algorithms, digest).map_err(WalkEnd::Refused)?;
    Ok(Rotation { envelope, replaced })
}

/// The envelope published at `root/<N+1>.json` after the trusted primary root version N of
/// `roots`, `None` when not found or when no version follows N.
///
/// # Errors
///
/// [`ReleaseSourceError`] when the release source fails for anything but not found.
fn next_root_envelope(
    roots: &TrustRoots,
    source: &dyn ReleaseSource,
) -> Result<Option<Vec<u8>>, ReleaseSourceError> {
    let Some(next) = roots.primary().root().version().get().checked_add(1) else {
        return Ok(None);
    };
    source.fetch(&format!("root/{next}.json"))
}
