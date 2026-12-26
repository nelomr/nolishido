// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What the log says of a failure: its kind, in the words of the updater, with nothing of what the
//! release location sent, no path and no text of the system or of another crate.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Mutex;

use nolishido_trust::{AwsLcSha256, Digest as _};
use serde_json::{Value, json};
use tauri::async_runtime::{block_on, spawn_blocking};
use tauri_plugin_updater::{Error as PluginError, RemoteRelease};
use tempfile::TempDir;

use super::super::glue_state::KeptFiles;
use super::super::next_check;
use super::super::recorded_warnings::warnings_of;
use super::super::started_trust::started_with;
use super::super::update_check_error::UpdateCheckError;
use super::super::update_install_error::UpdateInstallError;
use super::super::update_installer::UpdateInstaller;
use super::super::update_offer::offer_update;
use super::{RecordingPrompt, state_with_record, verified_update_naming};
use crate::domain::{CheckRun, CheckedArtifact, VerifiedUpdate};

/// A text that is not of the updater, inside an error.
const MARKER: &str = "api.example.com";

/// The error of the updater plugin for `response`, which it cannot read.
fn plugin_error_of_reading(response: Value) -> PluginError {
    serde_json::from_value::<RemoteRelease>(response)
        .expect_err("a response that the plugin refuses")
        .into()
}

/// The warnings of a check that failed with `error`.
fn warnings_of_a_check(error: impl Into<UpdateCheckError>) -> Vec<String> {
    let directory = TempDir::new().expect("a temporary directory");
    let state = state_with_record(&directory, 0);
    warnings_of(|| {
        next_check(&mut CheckRun::default(), &state, Err(error.into()));
    })
}

#[test]
fn update_response_that_the_updater_plugin_cannot_read_is_logged_without_its_text() {
    let refused = [
        json!({ "version": "0.6.0", "platforms": MARKER }),
        json!({ "version": "0.6.0", "url": MARKER, "signature": "" }),
    ];

    let warnings = refused.map(|response| warnings_of_a_check(plugin_error_of_reading(response)));

    assert_eq!(
        warnings,
        [
            ["update check failed: the updater plugin could not read the update response"],
            ["update check failed: the updater plugin could not read the update response"],
        ],
        "the log must tell what failed, with nothing of the response"
    );
}

#[test]
fn check_that_the_updater_plugin_fails_is_logged_by_its_kind() {
    let not_read = plugin_error_of_reading(json!({ "version": "0.6.0", "platforms": MARKER }));

    let warnings = [
        not_read,
        PluginError::TargetsNotFound(vec![MARKER.to_owned()]),
        PluginError::Network(MARKER.to_owned()),
    ]
    .map(warnings_of_a_check);

    assert_eq!(
        warnings,
        [
            ["update check failed: the updater plugin could not read the update response"],
            ["update check failed: the update response has no entry for this platform"],
            ["update check failed: the updater plugin failed for another reason"],
        ],
        "the log must tell the kind of each failure, with nothing that the error holds"
    );
}

#[test]
fn check_that_stopped_halfway_is_logged_without_the_reason_of_the_task() {
    let stopped = block_on(spawn_blocking(|| panic!("{MARKER}"))).expect_err("a task that panics");

    let warnings = warnings_of_a_check(stopped);

    assert_eq!(
        warnings,
        ["update check failed: it stopped halfway"],
        "the log must tell that the check stopped, with nothing that the task said"
    );
}

#[test]
fn update_record_that_cannot_be_read_is_logged_by_its_kind() {
    let directory = TempDir::new().expect("a temporary directory");
    let record = directory.path().join("update-record.json");
    fs::create_dir(&record).expect("a directory in the place of the file");
    let kind = fs::read(&record)
        .expect_err("a directory is no file")
        .kind();

    let warnings = warnings_of(|| {
        started_with(&KeptFiles::in_directory(directory.path()));
    });

    assert_eq!(
        warnings,
        [format!("update record not read: {kind}")],
        "the log must tell the kind of the failure, not the text of the system"
    );
}

/// An installer whose artifact is one byte and whose install fails once with this error of the
/// updater plugin.
struct FailingPlugin(Mutex<Option<PluginError>>);

impl UpdateInstaller for FailingPlugin {
    fn download(
        &self,
        _update: &VerifiedUpdate,
    ) -> impl Future<Output = Result<Vec<u8>, UpdateInstallError>> + Send {
        std::future::ready(Ok(vec![7]))
    }

    fn install(&self, _artifact: CheckedArtifact) -> Result<(), UpdateInstallError> {
        let error = self.0.lock().expect("the error of the plugin").take();
        Err(error.expect("one install").into())
    }
}

/// The warnings of an accepted update to 0.5.0 whose install failed with `error` of the updater
/// plugin.
fn warnings_of_an_install(error: PluginError) -> Vec<String> {
    let sha256 = AwsLcSha256
        .sha256(&[7])
        .expect("the SHA-256 of the artifact");
    let update = verified_update_naming(sha256, 1, "0.5.0", None);
    let installer = FailingPlugin(Mutex::new(Some(error)));
    warnings_of(|| {
        block_on(offer_update(
            &update,
            &mut BTreeSet::new(),
            &RecordingPrompt::accepting(),
            &installer,
        ));
    })
}

#[test]
fn install_that_fails_with_a_path_in_its_error_is_logged_without_the_path() {
    let directory = TempDir::new().expect("a temporary directory");
    let home = directory.path().join("home-of-a-person");
    let no_temporary_folder = tempfile::Builder::new()
        .tempdir_in(&home)
        .expect_err("no folder can be made in one that does not exist");

    let warnings = [
        PluginError::Io(no_temporary_folder),
        PluginError::PreviousAppNotRestored(home.join("previous.app")),
    ]
    .map(warnings_of_an_install);

    assert_eq!(
        warnings,
        [
            ["update 0.5.0 not installed: a file or a folder could not be read or written"],
            ["update 0.5.0 not installed: the previous app could not be put back"],
        ],
        "the log must tell the version and what failed, with no path"
    );
}

#[test]
fn install_that_the_updater_plugin_fails_is_logged_by_its_kind() {
    let not_written = "update 0.5.0 not installed: a file or a folder could not be read or written";
    let signature = "update 0.5.0 not installed: the signature of the update was refused";

    let warnings = [
        PluginError::Io(io::Error::other(MARKER)),
        PluginError::TempDirNotFound,
        PluginError::TempDirNotOnSameMountPoint,
        PluginError::PreviousAppNotRestored(PathBuf::from(MARKER)),
        PluginError::SignatureUtf8(MARKER.to_owned()),
        PluginError::SignedVersionMismatch {
            signed: MARKER.to_owned(),
            announced: MARKER.to_owned(),
        },
        PluginError::MissingSignedVersion,
        PluginError::InvalidUpdaterFormat,
        PluginError::Network(MARKER.to_owned()),
    ]
    .map(warnings_of_an_install);

    assert_eq!(
        warnings,
        [
            [not_written],
            [not_written],
            [not_written],
            ["update 0.5.0 not installed: the previous app could not be put back"],
            [signature],
            [signature],
            [signature],
            ["update 0.5.0 not installed: the file cannot be installed"],
            ["update 0.5.0 not installed: the updater plugin failed for another reason"],
        ],
        "the log must tell the kind of each failure, with nothing that the error holds"
    );
}
