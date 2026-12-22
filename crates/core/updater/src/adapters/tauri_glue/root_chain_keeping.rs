// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The root chain walk of one check, with the rotated roots kept for the next start.

use nolishido_trust::{AwsLcSha256, SignatureAlgorithm};

use super::super::file_root_chain_file::FileRootChainFile;
use super::super::root_chain_json::chain_file_bytes;
use super::super::walk_root_chain;
use super::glue_state::TrustState;
use crate::domain::UpdaterError;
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
    let (rotated, walked) = walk_root_chain(&mut trust.roots, source, algorithms, &AwsLcSha256);
    if !rotated.is_empty() {
        trust.chain.extend(rotated);
        let written =
            chain_file_bytes(&trust.chain).is_some_and(|bytes| chain_file.replace(&bytes).is_ok());
        if !written {
            log::warn!("root chain file not written; the rotated roots stay trusted in memory");
        }
    }
    walked
}
