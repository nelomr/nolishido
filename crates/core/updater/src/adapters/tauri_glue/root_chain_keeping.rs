// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The root chain walk of a check or of a request for the newest roots, with the rotated roots kept
//! for the next start and put in force for the other parts of the app.

use nolishido_trust::{AwsLcSha256, SignatureAlgorithm};

use super::super::file_root_chain_file::FileRootChainFile;
use super::super::root_chain_json::chain_file_bytes;
use super::super::root_chain_walk::{Rotation, WalkEnd, walk};
use super::glue_state::TrustState;
use crate::domain::{UpdaterError, VerifiedRoots};
use crate::ports::{ReleaseSource, RootChainFile};

#[cfg(test)]
mod tests;

/// Walks the root chain from the newest trusted root and appends the rotated envelopes to the kept
/// chain; a chain file that cannot be written is logged and the rotation stays in memory.
///
/// # Errors
///
/// [`UpdaterError::ReleaseUnavailable`] when a root version cannot be fetched; the rotations before
/// it stay trusted and kept.
pub(super) fn walk_and_keep(
    trust: &mut TrustState,
    source: &dyn ReleaseSource,
    chain_file: &FileRootChainFile,
    algorithms: &[&dyn SignatureAlgorithm],
) -> Result<(), UpdaterError> {
    walk_keeping(trust, source, chain_file, algorithms).for_a_check()
}

/// As [`walk_and_keep`], and it says how the walk ended.
pub(super) fn walk_keeping(
    trust: &mut TrustState,
    source: &dyn ReleaseSource,
    chain_file: &FileRootChainFile,
    algorithms: &[&dyn SignatureAlgorithm],
) -> WalkEnd {
    let (rotations, end) = walk(&mut trust.roots, source, algorithms, &AwsLcSha256);
    if !rotations.is_empty() {
        keep(trust, rotations, chain_file);
    }
    end
}

/// Adds `rotations` to what `trust` keeps and writes the chain file; then the roots rotated to are
/// in force for the other parts of the app.
fn keep(trust: &mut TrustState, rotations: Vec<Rotation>, chain_file: &FileRootChainFile) {
    for rotation in rotations {
        trust.chain.push(rotation.envelope);
        trust.earlier.push(rotation.replaced);
    }
    let written =
        chain_file_bytes(&trust.chain).is_some_and(|bytes| chain_file.replace(&bytes).is_ok());
    if !written {
        log::warn!("root chain file not written; the rotated roots stay trusted in memory");
    }
    let in_force = VerifiedRoots::new(trust.roots.clone(), trust.earlier.clone());
    trust.published.replace(in_force);
}
