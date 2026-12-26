// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The update offer after a verified check: a user who picks "Later" is asked and nothing is
//! downloaded or installed; a declined version is not offered again in the same process, and a
//! newer version is; the prompt shows the verified release notes, an invisible character as its
//! code. The chain file a check writes after rotating reads back at the next start as the same
//! chain. The run of checks counts from the update record that the app keeps, and its delay is drawn
//! at random.

mod accepted_update_not_installed;
mod failures_logged_in_our_words;
mod roots_for_a_later_plugin;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nolishido_trust::{Clock as _, Timestamp};
use tauri::async_runtime::block_on;
use tempfile::TempDir;

use super::super::root_chain_json::{chain_envelopes, chain_file_bytes};
use super::glue_state::{GlueState, KeptFiles};
use super::started_trust::started_with;
use super::system_clock::SystemClock;
use super::update_check_error::UpdateCheckError;
use super::update_install_error::UpdateInstallError;
use super::update_installer::UpdateInstaller;
use super::update_offer::offer_update;
use super::{next_check, random_number};
use crate::domain::{
    CheckRun, CheckedArtifact, ReleaseLocation, ReleaseManifest, ReleaseTarget, ReleaseVersion,
    TargetKey, VerifiedUpdate,
};
use crate::ports::UpdatePrompt;

/// A prompt that gives a fixed answer and records whether the user was asked and the release
/// notes it showed.
struct RecordingPrompt {
    accepts: bool,
    asked: AtomicBool,
    shown_notes: Mutex<Option<String>>,
}

impl RecordingPrompt {
    /// A prompt where the user picks "Later".
    fn declining() -> Self {
        Self {
            accepts: false,
            asked: AtomicBool::new(false),
            shown_notes: Mutex::new(None),
        }
    }

    /// A prompt where the user picks "Install and restart".
    fn accepting() -> Self {
        Self {
            accepts: true,
            asked: AtomicBool::new(false),
            shown_notes: Mutex::new(None),
        }
    }

    fn was_asked(&self) -> bool {
        self.asked.load(Ordering::SeqCst)
    }

    /// The release notes the prompt showed, `None` when it showed none or was not asked.
    fn shown_notes(&self) -> Option<String> {
        self.shown_notes.lock().expect("the recorded notes").clone()
    }
}

impl UpdatePrompt for RecordingPrompt {
    fn confirm(&self, _version: &ReleaseVersion, notes: Option<&str>) -> bool {
        self.asked.store(true, Ordering::SeqCst);
        *self.shown_notes.lock().expect("the recorded notes") = notes.map(str::to_owned);
        self.accepts
    }

    fn warn_unconfirmed(&self, _days: u64) {}

    fn warn_not_installed(&self, _version: &ReleaseVersion) {}
}

/// An installer that records whether a download or an install started.
#[derive(Default)]
struct RecordingInstaller {
    downloaded: AtomicBool,
    installed: AtomicBool,
}

impl UpdateInstaller for RecordingInstaller {
    fn download(
        &self,
        _update: &VerifiedUpdate,
    ) -> impl Future<Output = Result<Vec<u8>, UpdateInstallError>> + Send {
        self.downloaded.store(true, Ordering::SeqCst);
        std::future::ready(Ok(Vec::new()))
    }

    fn install(&self, _artifact: CheckedArtifact) -> Result<(), UpdateInstallError> {
        self.installed.store(true, Ordering::SeqCst);
        Ok(())
    }
}

/// Release notes only the verified manifest of the notes test carries.
const RELEASE_NOTES: &str = "Fixes the tray menu after the computer wakes.";

/// A verified update to `version` for one target, without release notes.
fn verified_update(version: &str) -> VerifiedUpdate {
    verified_update_with_notes(version, None)
}

/// A verified update to `version` for one target, carrying the release `notes`.
fn verified_update_with_notes(version: &str, notes: Option<&str>) -> VerifiedUpdate {
    verified_update_naming([0; 32], 1, version, notes)
}

/// A verified update to `version` for one target, whose artifact has this `sha256` and `size`.
fn verified_update_naming(
    sha256: [u8; 32],
    size: u64,
    version: &str,
    notes: Option<&str>,
) -> VerifiedUpdate {
    let key = TargetKey::parse("darwin-aarch64").expect("a target key");
    let target = ReleaseTarget::new(
        "https://releases.example.com/app/update.app.tar.gz",
        sha256,
        size,
    )
    .expect("a release target");
    let manifest = ReleaseManifest::new(
        ReleaseVersion::parse(version).expect("a release version"),
        BTreeMap::from([(key.clone(), target)]),
        "minisign public key".to_owned(),
        Timestamp::new(0),
        Timestamp::new(1),
    )
    .expect("a release manifest")
    .with_notes(notes.map(str::to_owned));
    VerifiedUpdate::new(&manifest, manifest.target(&key).expect("the listed target"))
}

#[test]
fn declined_update_installs_nothing() {
    let prompt = RecordingPrompt::declining();
    let installer = RecordingInstaller::default();

    block_on(offer_update(
        &verified_update("0.5.0"),
        &mut BTreeSet::new(),
        &prompt,
        &installer,
    ));

    assert!(
        prompt.was_asked(),
        "the user must be asked before anything is downloaded"
    );
    assert!(
        !installer.downloaded.load(Ordering::SeqCst),
        "a declined update must download nothing"
    );
    assert!(
        !installer.installed.load(Ordering::SeqCst),
        "a declined update must install nothing"
    );
}

#[test]
fn declined_version_is_not_offered_again_in_the_same_process() {
    let mut declined = BTreeSet::new();
    block_on(offer_update(
        &verified_update("0.5.0"),
        &mut declined,
        &RecordingPrompt::declining(),
        &RecordingInstaller::default(),
    ));
    let next_prompt = RecordingPrompt::accepting();

    block_on(offer_update(
        &verified_update("0.5.0"),
        &mut declined,
        &next_prompt,
        &RecordingInstaller::default(),
    ));

    assert!(
        !next_prompt.was_asked(),
        "a declined version must not be offered again before the next start"
    );
}

#[test]
fn newer_version_is_offered_after_a_declined_one() {
    let mut declined = BTreeSet::new();
    block_on(offer_update(
        &verified_update("0.5.0"),
        &mut declined,
        &RecordingPrompt::declining(),
        &RecordingInstaller::default(),
    ));
    let next_prompt = RecordingPrompt::declining();

    block_on(offer_update(
        &verified_update("0.6.0"),
        &mut declined,
        &next_prompt,
        &RecordingInstaller::default(),
    ));

    assert!(
        next_prompt.was_asked(),
        "a version newer than the declined one must be offered"
    );
}

#[test]
fn chain_file_written_after_a_rotation_reads_back_as_the_same_chain() {
    let chain = vec![
        br#"{"payloadType":"root","version":2}"#.to_vec(),
        br#"{"payloadType":"root","version":3}"#.to_vec(),
    ];

    let read_back = chain_file_bytes(&chain).and_then(|bytes| chain_envelopes(&bytes));

    assert_eq!(
        read_back,
        Some(chain),
        "the chain file written after a rotation must read back as the same chain"
    );
}

#[test]
fn update_prompt_shows_the_verified_release_notes() {
    let prompt = RecordingPrompt::declining();

    block_on(offer_update(
        &verified_update_with_notes("0.5.0", Some(RELEASE_NOTES)),
        &mut BTreeSet::new(),
        &prompt,
        &RecordingInstaller::default(),
    ));

    assert_eq!(
        prompt.shown_notes().as_deref(),
        Some(RELEASE_NOTES),
        "the update prompt must show the verified manifest's release notes"
    );
}

/// The release notes that the prompt receives when an update carrying `notes` is offered.
fn notes_shown_for(notes: &str) -> Option<String> {
    let prompt = RecordingPrompt::declining();
    block_on(offer_update(
        &verified_update_with_notes("0.5.0", Some(notes)),
        &mut BTreeSet::new(),
        &prompt,
        &RecordingInstaller::default(),
    ));
    prompt.shown_notes()
}

#[test]
fn invisible_character_of_the_notes_is_shown_as_its_code() {
    let shown = ["a\u{202e}b", "a\u{fe0f}b", "a\u{a0}b", "a é ж b"].map(notes_shown_for);

    assert_eq!(
        shown.each_ref().map(Option::as_deref),
        [
            Some(r"a\u{202e}b"),
            Some(r"a\u{fe0f}b"),
            Some(r"a\u{a0}b"),
            Some("a é ж b"),
        ],
        "the prompt must receive the code of an invisible character, and any visible letter and space as they are"
    );
}

#[test]
fn lines_and_tabs_of_the_notes_stay() {
    let shown = notes_shown_for("one\ntwo\tthree\r\nfour\rfive\r");

    assert_eq!(
        shown.as_deref(),
        Some("one\ntwo\tthree\nfour\\u{d}five\\u{d}"),
        "the prompt must receive each line feed and tab, and the code of a carriage return with no line feed after it"
    );
}

/// The state of an app that starts in `directory` with an update record of `confirmed_at`.
fn state_with_record(directory: &TempDir, confirmed_at: u64) -> GlueState {
    std::fs::write(
        directory.path().join("update-record.json"),
        format!(r#"{{"confirmed_at":{confirmed_at}}}"#),
    )
    .expect("the update record's file");
    let files = KeptFiles::in_directory(directory.path());
    GlueState {
        trust: Mutex::new(started_with(&files)),
        location: ReleaseLocation::parse("https://releases.example.test/").expect("a location"),
        files,
        running_version: "0.5.0".to_owned(),
        prompt: Arc::new(RecordingPrompt::declining()),
    }
}

#[test]
fn failed_checks_tell_the_days_since_the_update_record_of_the_app() {
    let directory = TempDir::new().expect("a temporary directory");
    let now = SystemClock::read().expect("a clock after the epoch").now();
    // An hour over 20 days: the days told are the same for any delay of the test.
    let state = state_with_record(&directory, now.get() - 20 * 86_400 - 3_600);
    let mut run = CheckRun::default();

    let notices = [(); 2].map(|()| {
        let failed = Err(UpdateCheckError::ResponseMalformed);
        next_check(&mut run, &state, failed).notice
    });

    assert_eq!(
        notices,
        [None, Some(20)],
        "the second failed check must tell the days from the update record to the current time"
    );
}

#[test]
fn confirmed_check_of_the_app_waits_a_day() {
    let directory = TempDir::new().expect("a temporary directory");
    let state = state_with_record(&directory, 0);

    let next = next_check(&mut CheckRun::default(), &state, Ok(()));

    assert_eq!(
        next.sleep(0),
        Duration::from_hours(24),
        "the next check must start a day after a confirmed one"
    );
}

#[test]
fn random_delay_is_drawn_for_each_wait() {
    assert_ne!(
        random_number(),
        random_number(),
        "each wait must draw a number of its own"
    );
}
