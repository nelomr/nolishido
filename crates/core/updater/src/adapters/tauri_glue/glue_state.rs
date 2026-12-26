// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use nolishido_trust::{
    AwsLcEd25519, AwsLcMlDsa65, AwsLcSha256, SignatureAlgorithm, Timestamp, TrustRoots,
    VerifiedRoot,
};
use tauri::{AppHandle, Runtime};

use super::super::dialog_update_prompt::DialogUpdatePrompt;
use super::super::file_root_chain_file::FileRootChainFile;
use super::super::file_update_record::FileUpdateRecord;
use super::super::root_chain_loading::{LoadedRoots, loaded_roots};
use super::published_roots::PublishedRoots;
use crate::domain::{ReleaseLocation, UpdateRecord, UpdaterError, VerifiedRoots};
use crate::ports::UpdatePrompt;

/// The signature algorithms every release document is verified with.
pub(super) const ALGORITHMS: &[&dyn SignatureAlgorithm] = &[&AwsLcEd25519, &AwsLcMlDsa65];

/// The chain file's name in the app data directory.
const CHAIN_FILE_NAME: &str = "root-chain.json";

/// The name of the update record's file in the app data directory.
const RECORD_FILE_NAME: &str = "update-record.json";

/// The files the glue keeps between runs.
pub(super) struct KeptFiles {
    pub(super) chain: FileRootChainFile,
    pub(super) record: FileUpdateRecord,
}

impl KeptFiles {
    /// The files in the app data directory `directory`.
    pub(super) fn in_directory(directory: &Path) -> Self {
        Self {
            chain: FileRootChainFile::new(directory.join(CHAIN_FILE_NAME)),
            record: FileUpdateRecord::new(directory.join(RECORD_FILE_NAME)),
        }
    }
}

/// The trusted roots, those they replaced, oldest first, the chain envelopes accepted after the
/// embedded root, in order, the snapshot that the other parts of the app read, and the update
/// record: the one in memory is used, and its file serves the next start.
pub(super) struct TrustState {
    pub(super) roots: TrustRoots,
    pub(super) earlier: Vec<VerifiedRoot>,
    pub(super) chain: Vec<Vec<u8>>,
    pub(super) published: Arc<PublishedRoots>,
    /// `None` until the count begins, when no record was read at the start.
    pub(super) record: Option<UpdateRecord>,
    /// Whether the file of the record was there at the start and could not be read.
    pub(super) record_unreadable: bool,
}

impl TrustState {
    /// The state at the start: the roots trusted from `embedded_root` and the chain file, and the
    /// update record, both of `files`.
    ///
    /// # Errors
    ///
    /// [`UpdaterError`] when the embedded root does not verify.
    pub(super) fn load(
        embedded_root: &[u8],
        files: &KeptFiles,
        algorithms: &[&dyn SignatureAlgorithm],
    ) -> Result<Self, UpdaterError> {
        let LoadedRoots {
            roots,
            earlier,
            chain,
        } = loaded_roots(embedded_root, &files.chain, algorithms, &AwsLcSha256)?;
        let published = PublishedRoots::new(VerifiedRoots::new(roots.clone(), earlier.clone()));
        let read = files
            .record
            .read()
            .inspect_err(|error| log::warn!("update record not read: {}", error.kind()));
        Ok(Self {
            roots,
            earlier,
            chain,
            published: Arc::new(published),
            record_unreadable: read.is_err(),
            record: read.unwrap_or_default(),
        })
    }
}

/// What the glue keeps between checks; the trust state sits in one mutex, held for a whole check
/// or request for the newest roots, so one walk runs at a time.
pub(super) struct GlueState {
    pub(super) trust: Mutex<TrustState>,
    pub(super) location: ReleaseLocation,
    pub(super) files: KeptFiles,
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

    /// The time of the last confirmed check, `None` when there is no record. It is read also after
    /// a check that panicked, since it is only a date.
    pub(super) fn confirmed_at(&self) -> Option<Timestamp> {
        let trust = self.trust.lock().unwrap_or_else(PoisonError::into_inner);
        trust.record.as_ref().map(UpdateRecord::confirmed_at)
    }

    /// The state with the roots trusted from `embedded_root` and what the files in `directory`
    /// keep.
    ///
    /// # Errors
    ///
    /// [`UpdaterError`] when the embedded root does not verify.
    pub(super) fn load(
        location: ReleaseLocation,
        embedded_root: &[u8],
        directory: &Path,
        running_version: String,
        prompt: Arc<dyn UpdatePrompt + Send + Sync>,
    ) -> Result<Self, UpdaterError> {
        let files = KeptFiles::in_directory(directory);
        let trust = TrustState::load(embedded_root, &files, ALGORITHMS)?;
        Ok(Self {
            trust: Mutex::new(trust),
            location,
            files,
            running_version,
            prompt,
        })
    }
}
