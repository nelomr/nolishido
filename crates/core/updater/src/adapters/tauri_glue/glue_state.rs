// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use nolishido_trust::{AwsLcEd25519, AwsLcMlDsa65, AwsLcSha256, SignatureAlgorithm, TrustRoots};
use tauri::{AppHandle, Runtime};

use super::super::dialog_update_prompt::DialogUpdatePrompt;
use super::super::file_root_chain_file::FileRootChainFile;
use super::super::root_chain_loading::load_trust_roots;
use crate::domain::{ReleaseLocation, UpdaterError};
use crate::ports::UpdatePrompt;

/// The signature algorithms every release document is verified with.
pub(super) const ALGORITHMS: &[&dyn SignatureAlgorithm] = &[&AwsLcEd25519, &AwsLcMlDsa65];

/// The trusted roots and the chain envelopes accepted after the embedded root, in order.
pub(super) struct TrustState {
    pub(super) roots: TrustRoots,
    pub(super) chain: Vec<Vec<u8>>,
}

/// What the glue keeps between checks; the trust state sits in one mutex, held for a whole check.
pub(super) struct GlueState {
    pub(super) trust: Mutex<TrustState>,
    pub(super) location: ReleaseLocation,
    pub(super) chain_file: FileRootChainFile,
    pub(super) running_version: String,
    pub(super) prompt: Arc<dyn UpdatePrompt + Send + Sync>,
}

impl GlueState {
    /// The app's `prompt`, or the native dialog of `app` when it gives none.
    pub(super) fn prompt_or_dialog<R: Runtime>(
        prompt: Option<Box<dyn UpdatePrompt + Send + Sync>>,
        app: &AppHandle<R>,
    ) -> Arc<dyn UpdatePrompt + Send + Sync> {
        match prompt {
            Some(prompt) => Arc::from(prompt),
            None => Arc::new(DialogUpdatePrompt::new(app.clone())),
        }
    }

    /// The state with the roots trusted from `embedded_root` and the chain file at `chain_path`.
    ///
    /// # Errors
    ///
    /// [`UpdaterError`] when the embedded root does not verify.
    pub(super) fn load(
        location: ReleaseLocation,
        embedded_root: &[u8],
        chain_path: PathBuf,
        running_version: String,
        prompt: Arc<dyn UpdatePrompt + Send + Sync>,
    ) -> Result<Self, UpdaterError> {
        let chain_file = FileRootChainFile::new(chain_path);
        let (roots, chain) =
            load_trust_roots(embedded_root, &chain_file, ALGORITHMS, &AwsLcSha256)?;
        Ok(Self {
            trust: Mutex::new(TrustState { roots, chain }),
            location,
            chain_file,
            running_version,
            prompt,
        })
    }
}
