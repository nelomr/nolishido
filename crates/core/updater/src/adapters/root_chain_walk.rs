// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::{Digest, SignatureAlgorithm, TrustRoots};

use super::primary_root_rotation::rotate_primary;
use crate::domain::UpdaterError;
use crate::ports::ReleaseSource;

/// The most root versions one walk rotates through.
const MAX_WALK_STEPS: usize = 64;

/// Walks the published root chain from the trusted primary root of `roots`, rotating through each
/// next version that verifies, and returns the envelopes it rotated through, in order, together with
/// the walk's outcome.
///
/// The walk fetches `root/<N+1>.json`, N being the trusted primary root's version, until not found,
/// a root that fails to verify (the check continues with the last trusted root) or
/// [`MAX_WALK_STEPS`] rotations. Rotations already applied stay when a later fetch fails, and
/// their envelopes are returned with the error, so the caller keeps every verified rotation.
///
/// The outcome is [`UpdaterError::ReleaseUnavailable`] when the release source fails for anything
/// but not found.
pub fn walk_root_chain(
    roots: &mut TrustRoots,
    source: &dyn ReleaseSource,
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) -> (Vec<Vec<u8>>, Result<(), UpdaterError>) {
    let mut rotated = Vec::new();
    while rotated.len() < MAX_WALK_STEPS {
        let envelope = match next_root_envelope(roots, source) {
            Ok(Some(envelope)) => envelope,
            Ok(None) => break,
            Err(error) => return (rotated, Err(error)),
        };
        if rotate_primary(roots, &envelope, algorithms, digest).is_err() {
            break;
        }
        rotated.push(envelope);
    }
    (rotated, Ok(()))
}

/// The envelope published at `root/<N+1>.json` after the trusted primary root version N of
/// `roots`, `None` when not found or when no version follows N.
///
/// # Errors
///
/// [`UpdaterError::ReleaseUnavailable`] when the release source fails for anything but not found.
fn next_root_envelope(
    roots: &TrustRoots,
    source: &dyn ReleaseSource,
) -> Result<Option<Vec<u8>>, UpdaterError> {
    let Some(next) = roots.primary().root().version().get().checked_add(1) else {
        return Ok(None);
    };
    source
        .fetch(&format!("root/{next}.json"))
        .map_err(|_| UpdaterError::ReleaseUnavailable)
}
