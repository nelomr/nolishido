// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An app that checks: it runs version `0.5.0` unless the test says another, trusts the embedded root
//! version 1 and keeps its files in a temporary directory. The release location is in memory, the
//! clock always reads [`NOW`] and the plugin is what the test says it selects, whatever the response
//! holds.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use nolishido_trust::{Clock, Timestamp};
use serde_json::{Value, json};
use tempfile::TempDir;
use url::Url;

use crate::adapters::tauri_glue::fake_signing::FAKE_ALGORITHMS;
use crate::adapters::tauri_glue::glue_state::{KeptFiles, TrustState};
use crate::adapters::tauri_glue::release_confirmation::{
    CheckInputs, SelectedUpdate, begin_count, confirm_release,
};
use crate::adapters::tauri_glue::signed_release::{NOW, SignedRelease, TARGET};
use crate::adapters::tauri_glue::signed_root::root_envelope;
use crate::adapters::tauri_glue::started_trust::started_with;
use crate::adapters::tauri_glue::update_check_error::UpdateCheckError;
use crate::domain::{ReleaseSourceError, VerifiedUpdate};
use crate::ports::ReleaseSource;

/// Ten days before [`NOW`].
pub(super) const TEN_DAYS_AGO: u64 = NOW - 10 * 86_400;

/// What the plugin selects from an update response.
pub(super) type Selection = Result<Option<SelectedUpdate<()>>, UpdateCheckError>;

/// A clock that always reads [`NOW`].
struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        Timestamp::new(NOW)
    }
}

/// A release location that serves the bytes of each path it holds; any other path is not found.
pub(super) struct ServedFiles(BTreeMap<&'static str, Vec<u8>>);

impl ServedFiles {
    /// No file.
    pub(super) fn none() -> Self {
        Self(BTreeMap::new())
    }

    /// The documents of `release`, and no root version.
    pub(super) fn of(release: &SignedRelease) -> Self {
        Self(BTreeMap::from([
            ("app/latest.json", release.response.to_string().into_bytes()),
            ("app/timestamp.json", release.timestamp.clone()),
        ]))
    }

    /// The same files and root version 2.
    pub(super) fn with_root_two(mut self) -> Self {
        self.0.insert("root/2.json", root_envelope(2));
        self
    }
}

impl ReleaseSource for ServedFiles {
    fn fetch(&self, path: &str) -> Result<Option<Vec<u8>>, ReleaseSourceError> {
        Ok(self.0.get(path).cloned())
    }
}

/// A release location that does not answer.
pub(super) struct Unreachable;

impl ReleaseSource for Unreachable {
    fn fetch(&self, _path: &str) -> Result<Option<Vec<u8>>, ReleaseSourceError> {
        Err(ReleaseSourceError)
    }
}

/// The app, from its start.
pub(super) struct RunningApp {
    directory: TempDir,
    pub(super) trust: TrustState,
    pub(super) target: &'static str,
    pub(super) version: &'static str,
}

/// What a check answers, with each response the plugin was given to select from.
pub(super) struct Checked {
    pub(super) result: Result<Option<(VerifiedUpdate, ())>, UpdateCheckError>,
    pub(super) given: Vec<Value>,
}

impl RunningApp {
    /// The app started with no file kept.
    pub(super) fn started() -> Self {
        Self::started_in(TempDir::new().expect("a temporary directory"))
    }

    /// The app started with the update record's file holding `record`.
    pub(super) fn started_with_record(record: &str) -> Self {
        let directory = TempDir::new().expect("a temporary directory");
        fs::write(record_path(&directory), record).expect("the update record's file");
        Self::started_in(directory)
    }

    /// The app started with a directory in the place of the update record's file: something is there
    /// and no system and no user can read it as a file.
    pub(super) fn started_with_unreadable_record() -> Self {
        let directory = TempDir::new().expect("a temporary directory");
        fs::create_dir(record_path(&directory)).expect("a directory in the place of the file");
        Self::started_in(directory)
    }

    /// The app closed and started again with the files it left.
    pub(super) fn restarted(self) -> Self {
        Self::started_in(self.directory)
    }

    fn started_in(directory: TempDir) -> Self {
        let trust = started_with(&KeptFiles::in_directory(directory.path()));
        Self {
            directory,
            trust,
            target: TARGET,
            version: "0.5.0",
        }
    }

    /// One check of `source`, in which the plugin selects `selection`.
    pub(super) fn check(&mut self, source: &dyn ReleaseSource, selection: Selection) -> Checked {
        let files = KeptFiles::in_directory(self.directory.path());
        let inputs = CheckInputs {
            source,
            algorithms: FAKE_ALGORITHMS,
            clock: &FixedClock,
            running_target: self.target,
            running_version: self.version,
        };
        let mut given = Vec::new();
        begin_count(&mut self.trust, &files, FixedClock.now());
        let result = confirm_release(&mut self.trust, &files, &inputs, |response, _| {
            given.push(response);
            selection
        });
        Checked { result, given }
    }

    /// The time and the release manifest of the update record in memory.
    pub(super) fn record(&self) -> Option<(u64, Option<Value>)> {
        let record = self.trust.record.as_ref()?;
        let manifest = record
            .release_manifest()
            .map(|manifest| serde_json::from_slice(manifest).expect("the manifest is JSON"));
        Some((record.confirmed_at().get(), manifest))
    }

    /// The text of the update record's file, `None` when there is none.
    pub(super) fn record_file(&self) -> Option<String> {
        fs::read_to_string(record_path(&self.directory)).ok()
    }

    /// The directory in the place of the update record's file gives way to a file with `record`.
    pub(super) fn make_record_readable(&self, record: &str) {
        let path = record_path(&self.directory);
        fs::remove_dir(&path).expect("the directory removed");
        fs::write(path, record).expect("the update record's file");
    }

    /// From now on the update record cannot be written: a directory takes the place of the temporary
    /// file that each replacement is written to first, so no system and no user can write it.
    pub(super) fn make_record_unwritable(&self) {
        fs::create_dir(self.directory.path().join("update-record.json.tmp"))
            .expect("a directory in the place of the temporary file");
    }
}

/// The path of the update record's file in `directory`.
fn record_path(directory: &TempDir) -> PathBuf {
    directory.path().join("update-record.json")
}

/// The update record of ten days ago, with the manifest of `release`.
pub(super) fn record_of_ten_days_ago(release: &SignedRelease) -> String {
    json!({
        "confirmed_at": TEN_DAYS_AGO,
        "release_manifest": release.response["release_manifest"].clone(),
    })
    .to_string()
}

/// The update of `version` at `url`, as the plugin selects it.
pub(super) fn update_at(url: &str, version: &str) -> SelectedUpdate<()> {
    SelectedUpdate {
        url: Url::parse(url).expect("a url"),
        version: version.to_owned(),
        update: (),
    }
}
