// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What an app trusts and keeps when it starts from the embedded root version 1 and its files.

use std::path::Path;

use super::fake_signing::FAKE_ALGORITHMS;
use super::glue_state::{KeptFiles, TrustState};
use super::signed_root::root_envelope;

/// What an app with the embedded root version 1 trusts when it starts with the chain file at
/// `chain_path`.
pub(super) fn started(chain_path: &Path) -> TrustState {
    let directory = chain_path
        .parent()
        .expect("the directory of the chain file");
    started_with(&KeptFiles::in_directory(directory))
}

/// The state of an app with the embedded root version 1 when it starts with `files`.
pub(super) fn started_with(files: &KeptFiles) -> TrustState {
    TrustState::load(&root_envelope(1), files, FAKE_ALGORITHMS).expect("the embedded root verifies")
}

/// The version of the trusted root of `trust`.
pub(super) fn trusted_version(trust: &TrustState) -> u64 {
    trust.roots.primary().root().version().get()
}
