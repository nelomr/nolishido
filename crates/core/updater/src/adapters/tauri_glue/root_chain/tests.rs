// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The newest roots on request, over a release location in memory and a chain file in a temporary
//! directory: when they are an answer, why they are not, what stays after each failure, and that
//! one walk runs at a time while the roots in force are read at once.

use std::fs;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use nolishido_trust::TrustError;
use tempfile::TempDir;

use super::super::super::loopback_server::{response, serve};
use super::super::super::root_chain_json::chain_envelopes;
use super::super::fake_signing::FAKE_ALGORITHMS;
use super::super::glue_state::{GlueState, KeptFiles, TrustState};
use super::super::really_signed_root::really_signed_root;
use super::super::root_versions::{RootVersions, root_versions};
use super::super::signed_root::{
    root_envelope, root_envelope_expiring_at, root_envelope_of_another_key,
};
use super::{RootChain, newest_roots};
use crate::domain::{
    NewestRootsError, ReleaseLocation, ReleaseSourceError, ReleaseVersion, VerifiedRoots,
};
use crate::ports::{ReleaseSource, UpdatePrompt};

/// The longest that a test waits for what must come at once.
const LIMIT: Duration = Duration::from_secs(1);

/// How long a request that must wait is watched.
const WATCHED: Duration = Duration::from_millis(200);

/// What a release location gives for a path.
type Fetched = Result<Option<Vec<u8>>, ReleaseSourceError>;

/// What a request for the newest roots gives.
type Newest = Result<Arc<VerifiedRoots>, NewestRootsError>;

/// A release location that gives for each path what the function says.
struct Location<F>(F);

impl<F: Fn(&str) -> Fetched> ReleaseSource for Location<F> {
    fn fetch(&self, path: &str) -> Fetched {
        (self.0)(path)
    }
}

/// A release location that finds nothing.
const EMPTY: Location<fn(&str) -> Fetched> = Location(|_| Ok(None));

/// What a release location that serves root version 2 gives for `path`, and `after` for version 3.
fn root_two_and(after: impl Fn() -> Fetched, path: &str) -> Fetched {
    match path {
        "root/2.json" => Ok(Some(root_envelope(2))),
        "root/3.json" => after(),
        _ => Ok(None),
    }
}

/// A prompt that nobody sees: a request for roots asks the user nothing.
struct UnseenPrompt;

impl UpdatePrompt for UnseenPrompt {
    fn confirm(&self, _version: &ReleaseVersion, _notes: Option<&str>) -> bool {
        false
    }

    fn warn_unconfirmed(&self, _days: u64) {}

    fn warn_not_installed(&self, _version: &ReleaseVersion) {}
}

/// An app that has started, with its files in a temporary directory.
struct StartedApp {
    directory: TempDir,
    state: Arc<GlueState>,
    chain: RootChain,
}

impl StartedApp {
    /// The first start of an app with the embedded root version 1.
    fn new() -> Self {
        Self::with_embedded_root(&root_envelope(1))
    }

    /// The first start of an app with `embedded_root`.
    fn with_embedded_root(embedded_root: &[u8]) -> Self {
        let directory = TempDir::new().expect("a temporary directory");
        Self::started_in(directory, embedded_root)
    }

    /// The app of [`StartedApp::new`] closed and started again with the files it left.
    fn restarted(self) -> Self {
        Self::started_in(self.directory, &root_envelope(1))
    }

    fn started_in(directory: TempDir, embedded_root: &[u8]) -> Self {
        let files = KeptFiles::in_directory(directory.path());
        let trust = TrustState::load(embedded_root, &files, FAKE_ALGORITHMS)
            .expect("the embedded root verifies");
        let state = Arc::new(GlueState {
            trust: Mutex::new(trust),
            location: ReleaseLocation::parse("https://releases.example.test/").expect("a location"),
            files,
            running_version: "0.5.0".to_owned(),
            prompt: Arc::new(UnseenPrompt),
        });
        Self {
            directory,
            chain: RootChain::new(Arc::clone(&state)),
            state,
        }
    }

    /// The newest roots, asked of `source`.
    fn newest(&self, source: &dyn ReleaseSource) -> Newest {
        newest_roots(&self.state, source, FAKE_ALGORITHMS)
    }

    /// The newest roots, asked of `source` from another thread.
    fn newest_apart(&self, source: impl ReleaseSource + Send + 'static) -> JoinHandle<Newest> {
        let state = Arc::clone(&self.state);
        thread::spawn(move || newest_roots(&state, &source, FAKE_ALGORITHMS))
    }

    /// The versions in force.
    fn in_force(&self) -> RootVersions {
        root_versions(&self.chain.in_force())
    }

    /// The versions in force, `None` when they do not come within [`LIMIT`].
    fn in_force_at_once(&self) -> Option<RootVersions> {
        let chain = self.chain.clone();
        let (given, versions) = channel();
        thread::spawn(move || given.send(root_versions(&chain.in_force())));
        versions.recv_timeout(LIMIT).ok()
    }

    /// The envelopes of the chain file, `None` when there is no file.
    fn chain_file(&self) -> Option<Vec<Vec<u8>>> {
        let bytes = fs::read(self.directory.path().join("root-chain.json")).ok()?;
        Some(chain_envelopes(&bytes).expect("a well formed chain file"))
    }
}

/// The versions that `newest` gives, for a comparison and for a failure message.
fn versions_given(newest: &Newest) -> Result<RootVersions, &NewestRootsError> {
    newest.as_deref().map(root_versions)
}

/// Whether `newest` gives exactly `versions`.
fn gives(newest: &Newest, versions: &RootVersions) -> bool {
    matches!(versions_given(newest), Ok(given) if given == *versions)
}

#[test]
fn later_root_version_is_given_and_kept() {
    let app = StartedApp::new();
    let rotated = (2, vec![1]);

    let newest = app.newest(&Location(|path: &str| root_two_and(|| Ok(None), path)));
    let in_force = app.in_force();
    let at_the_next_start = app.restarted().in_force();

    assert!(
        gives(&newest, &rotated),
        "expected version 2 with version 1 before it, got {:?}",
        versions_given(&newest)
    );
    assert_eq!(
        [in_force, at_the_next_start],
        [rotated.clone(), rotated],
        "the version given must be in force at once and at the next start"
    );
}

#[test]
fn no_later_root_version_gives_the_one_in_force() {
    let newest = StartedApp::new().newest(&EMPTY);

    assert!(
        gives(&newest, &(1, Vec::new())),
        "expected version 1 with none before it, got {:?}",
        versions_given(&newest)
    );
}

#[test]
fn release_location_that_does_not_answer_gives_no_newest_roots() {
    let app = StartedApp::new();

    let newest = app.newest(&Location(|_: &str| Err(ReleaseSourceError)));

    assert!(
        matches!(newest, Err(NewestRootsError::Unavailable)),
        "expected Unavailable, got {:?}",
        versions_given(&newest)
    );
    assert_eq!(
        app.in_force(),
        (1, Vec::new()),
        "version 1 must stay in force"
    );
}

#[test]
fn next_root_version_that_is_refused_gives_no_newest_roots() {
    let served = [root_envelope_of_another_key(2), root_envelope(3)];

    let [not_signed, skipping] = served.map(|envelope| {
        let app = StartedApp::new();
        let newest = app.newest(&Location(|path: &str| {
            Ok((path == "root/2.json").then(|| envelope.clone()))
        }));
        (newest, app.in_force(), app.chain_file())
    });

    assert!(
        matches!(
            not_signed.0,
            Err(NewestRootsError::NextRootRefused(
                TrustError::ThresholdNotMet
            ))
        ),
        "expected ThresholdNotMet for a root that the keys of version 1 did not sign, got {:?}",
        versions_given(&not_signed.0)
    );
    assert!(
        matches!(
            skipping.0,
            Err(NewestRootsError::NextRootRefused(
                TrustError::RootVersionNotNext
            ))
        ),
        "expected RootVersionNotNext for version 3 in the place of version 2, got {:?}",
        versions_given(&skipping.0)
    );
    assert_eq!(
        [not_signed.1, skipping.1],
        [(1, Vec::new()), (1, Vec::new())],
        "version 1 must stay in force"
    );
    assert_eq!(
        [not_signed.2, skipping.2],
        [None, None],
        "a refused root must not be written to the chain file"
    );
}

#[test]
fn failure_after_a_rotation_keeps_the_rotation() {
    let app = StartedApp::new();

    let newest = app.newest(&Location(|path: &str| {
        root_two_and(|| Err(ReleaseSourceError), path)
    }));
    let in_force = app.in_force();
    let at_the_next_start = app.restarted().in_force();

    assert!(
        matches!(newest, Err(NewestRootsError::Unavailable)),
        "expected Unavailable, got {:?}",
        versions_given(&newest)
    );
    assert_eq!(
        [in_force, at_the_next_start],
        [(2, vec![1]), (2, vec![1])],
        "the version rotated to before the failure must be in force at once and at the next start"
    );
}

#[test]
fn refusal_after_a_rotation_keeps_the_rotation() {
    let app = StartedApp::new();

    let newest = app.newest(&Location(|path: &str| {
        root_two_and(|| Ok(Some(root_envelope_of_another_key(3))), path)
    }));
    let in_force = app.in_force();
    let at_the_next_start = app.restarted().in_force();

    assert!(
        matches!(
            newest,
            Err(NewestRootsError::NextRootRefused(
                TrustError::ThresholdNotMet
            ))
        ),
        "expected ThresholdNotMet for version 3, got {:?}",
        versions_given(&newest)
    );
    assert_eq!(
        [in_force, at_the_next_start],
        [(2, vec![1]), (2, vec![1])],
        "the version rotated to before the refusal must be in force at once and at the next start"
    );
}

#[test]
fn more_root_versions_than_one_walk_takes_need_another_request() {
    let app = StartedApp::new();
    let source = Location(|path: &str| {
        let version = (2..=66).find(|version| path == format!("root/{version}.json"));
        Ok(version.map(root_envelope))
    });

    let [first, second] = [(); 2].map(|()| app.newest(&source));

    assert!(
        matches!(first, Err(NewestRootsError::Unavailable)),
        "expected Unavailable while there are versions left, got {:?}",
        versions_given(&first)
    );
    assert!(
        gives(&second, &(66, (1..=65).collect())),
        "expected version 66 with the 65 it replaced before it, got {:?}",
        versions_given(&second)
    );
}

#[test]
fn as_many_root_versions_as_one_walk_takes_need_another_request() {
    let app = StartedApp::new();
    let source = Location(|path: &str| {
        let version = (2..=65).find(|version| path == format!("root/{version}.json"));
        Ok(version.map(root_envelope))
    });

    let [first, second] = [(); 2].map(|()| app.newest(&source));

    assert!(
        matches!(first, Err(NewestRootsError::Unavailable)),
        "expected Unavailable from a walk that did not hear that no version is left, got {:?}",
        versions_given(&first)
    );
    assert!(
        gives(&second, &(65, (1..=64).collect())),
        "expected version 65 with the 64 it replaced before it, got {:?}",
        versions_given(&second)
    );
}

#[test]
fn newest_roots_are_asked_of_the_release_location_of_the_app() {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let directory = TempDir::new().expect("a temporary directory");
    // Only the next root version is not found; any other path fails.
    let location = serve(|target| match target {
        "/stable/root/2.json" => response("404 Not Found", "", b""),
        _ => response("500 Internal Server Error", "", b""),
    });
    let state = GlueState::load(
        location,
        &really_signed_root(),
        directory.path(),
        "0.5.0".to_owned(),
        Arc::new(UnseenPrompt),
    )
    .expect("the embedded root verifies");

    let newest = RootChain::new(Arc::new(state)).newest();

    assert!(
        gives(&newest, &(1, Vec::new())),
        "expected the embedded root with none before it, got {:?}",
        versions_given(&newest)
    );
}

#[test]
fn newest_root_that_has_expired_is_given_with_its_expiry() {
    let long_ago = 1;
    let app = StartedApp::with_embedded_root(&root_envelope_expiring_at(1, long_ago));

    let newest = app.newest(&EMPTY);

    let given = newest.as_deref().map(|roots| {
        let expiry = roots.trust_roots().primary().root().expires_at();
        (root_versions(roots), expiry.get())
    });
    assert!(
        matches!(&given, Ok(expired) if *expired == ((1, Vec::new()), long_ago)),
        "expected version 1 with the expiry {long_ago}, got {given:?}"
    );
}

/// Who asked the release location, and for which path.
type Asked = (&'static str, String);

/// A release location that serves root version 2, tells each path that `name` asks for, and holds
/// every answer until the other side of `held` is dropped.
struct WatchedLocation {
    name: &'static str,
    asked: Sender<Asked>,
    held: Option<Receiver<()>>,
}

impl ReleaseSource for WatchedLocation {
    fn fetch(&self, path: &str) -> Fetched {
        // The test may have ended, and then nobody reads what was asked.
        let _ = self.asked.send((self.name, path.to_owned()));
        if let Some(held) = &self.held {
            let _ = held.recv();
        }
        root_two_and(|| Ok(None), path)
    }
}

#[test]
fn roots_in_force_do_not_wait_for_the_host() {
    let app = StartedApp::new();
    let (asked, asks) = channel();
    let (answer, held) = channel::<()>();

    let request = app.newest_apart(WatchedLocation {
        name: "request",
        asked,
        held: Some(held),
    });
    let waits_for = asks.recv_timeout(LIMIT);
    let in_force = app.in_force_at_once();
    drop(answer);
    // What it gives is of another test; its walk ends here.
    let _ = request.join();

    assert_eq!(
        in_force,
        Some((1, Vec::new())),
        "version 1 must be given while a walk waits for the release location"
    );
    assert_eq!(
        waits_for,
        Ok(("request", "root/2.json".to_owned())),
        "a walk must have been waiting for version 2"
    );
}

#[test]
fn two_requests_at_once_walk_one_after_the_other() {
    let app = StartedApp::new();
    let (asked, asks) = channel();
    let (answer, held) = channel::<()>();

    let first = app.newest_apart(WatchedLocation {
        name: "first",
        asked: asked.clone(),
        held: Some(held),
    });
    let first_ask = asks.recv_timeout(LIMIT);
    let second = app.newest_apart(WatchedLocation {
        name: "second",
        asked,
        held: None,
    });
    let asked_meanwhile = asks.recv_timeout(WATCHED);
    drop(answer);
    let newest = [first, second].map(|request| request.join().expect("the request ends"));
    let later_asks: Vec<Asked> = asks.iter().collect();

    assert_eq!(
        (first_ask, asked_meanwhile),
        (
            Ok(("first", "root/2.json".to_owned())),
            Err(RecvTimeoutError::Timeout)
        ),
        "the second request must ask for nothing while the first one waits"
    );
    assert_eq!(
        later_asks,
        [
            ("first", "root/3.json".to_owned()),
            ("second", "root/3.json".to_owned())
        ],
        "the second request must walk by itself once the first one has ended"
    );
    assert!(
        newest.iter().all(|given| gives(given, &(2, vec![1]))),
        "expected version 2 with version 1 before it for both, got {:?}",
        newest.each_ref().map(versions_given)
    );
    assert_eq!(
        app.chain_file(),
        Some(vec![root_envelope(2)]),
        "the chain file must hold version 2 once"
    );
}

#[test]
fn request_after_a_walk_that_stopped_halfway_fails() {
    let app = StartedApp::new();
    let stopped = app.newest_apart(Location(|path: &str| {
        root_two_and(|| panic!("the walk stops after version 2"), path)
    }));
    // The panic is the walk that stopped halfway.
    let _ = stopped.join();

    let newest = app.newest(&EMPTY);

    assert!(
        matches!(newest, Err(NewestRootsError::TrustUnavailable)),
        "expected TrustUnavailable, got {:?}",
        versions_given(&newest)
    );
    assert_eq!(
        app.in_force(),
        (1, Vec::new()),
        "the roots in force before that walk must stay"
    );
}
