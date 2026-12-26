// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "User is told when an accepted update is not installed": an installer that fails at
//! one step, and a user who does not close the text before the offer has ended.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use nolishido_trust::{AwsLcSha256, Digest as _};

use super::super::update_install_error::UpdateInstallError;
use super::super::update_installer::UpdateInstaller;
use super::super::update_offer::offer_and_tell;
use super::{verified_update, verified_update_naming};
use crate::domain::{CheckedArtifact, ReleaseVersion, VerifiedUpdate};
use crate::ports::UpdatePrompt;

/// The longest that the test waits for what must come at once, on a computer under load.
const LIMIT: Duration = Duration::from_secs(20);

/// A prompt with a fixed answer to the offer, which gives each text that it shows and then waits
/// until the user closes it.
struct TellingPrompt {
    accepts: bool,
    texts: Sender<String>,
    closed: Mutex<Receiver<()>>,
}

impl TellingPrompt {
    fn show(&self, text: String) {
        // Neither can fail while the test runs; the wait ends when the test drops the other side.
        let _ = self.texts.send(text);
        let _ = self.closed.lock().expect("the closed text").recv();
    }
}

impl UpdatePrompt for TellingPrompt {
    fn confirm(&self, _version: &ReleaseVersion, _notes: Option<&str>) -> bool {
        self.accepts
    }

    fn warn_unconfirmed(&self, days: u64) {
        self.show(format!("no check in {days} days"));
    }

    fn warn_not_installed(&self, version: &ReleaseVersion) {
        self.show(format!("{version} not installed"));
    }
}

/// An installer that downloads these bytes, or none, and whose install fails.
struct FailingInstaller {
    downloads: Option<Vec<u8>>,
    install_tried: AtomicBool,
}

impl FailingInstaller {
    fn downloading(downloads: Option<Vec<u8>>) -> Arc<Self> {
        Arc::new(Self {
            downloads,
            install_tried: AtomicBool::new(false),
        })
    }

    fn tried_to_install(&self) -> bool {
        self.install_tried.load(Ordering::SeqCst)
    }
}

impl UpdateInstaller for FailingInstaller {
    fn download(
        &self,
        _update: &VerifiedUpdate,
    ) -> impl Future<Output = Result<Vec<u8>, UpdateInstallError>> + Send {
        std::future::ready(
            self.downloads
                .clone()
                .ok_or(UpdateInstallError::Unavailable),
        )
    }

    fn install(&self, _artifact: CheckedArtifact) -> Result<(), UpdateInstallError> {
        self.install_tried.store(true, Ordering::SeqCst);
        Err(tauri_plugin_updater::Error::InvalidUpdaterFormat.into())
    }
}

/// Every text that the user is shown when `update` is offered and they accept it or not. The offer
/// must end while the text is still open. The texts end when the last thread that shows one leaves
/// the prompt, so one more text is never missed.
fn texts_shown(
    update: VerifiedUpdate,
    installer: &Arc<FailingInstaller>,
    accepts: bool,
) -> Vec<String> {
    let (texts, shown) = channel();
    let (open, closed) = channel();
    let (ended, has_ended) = channel();
    let prompt: Arc<dyn UpdatePrompt + Send + Sync> = Arc::new(TellingPrompt {
        accepts,
        texts,
        closed: Mutex::new(closed),
    });
    let installer = Arc::clone(installer);

    thread::spawn(move || {
        offer_and_tell(&update, &mut BTreeSet::new(), &prompt, installer.as_ref());
        drop(prompt);
        let _ = ended.send(());
    });
    assert_eq!(
        has_ended.recv_timeout(LIMIT),
        Ok(()),
        "the offer must end while the text waits for the user"
    );
    drop::<Sender<()>>(open);

    let mut all = Vec::new();
    let end = loop {
        match shown.recv_timeout(LIMIT) {
            Ok(text) => all.push(text),
            Err(end) => break end,
        }
    };
    assert_eq!(
        end,
        RecvTimeoutError::Disconnected,
        "every thread that shows a text must end"
    );
    all
}

#[test]
fn failed_download_of_an_accepted_update_is_told() {
    let installer = FailingInstaller::downloading(None);

    let texts = texts_shown(verified_update("0.5.0"), &installer, true);

    assert_eq!(
        texts,
        ["0.5.0 not installed"],
        "a failed download must be told once"
    );
    assert!(
        !installer.tried_to_install(),
        "a failed download must install nothing"
    );
}

#[test]
fn refused_artifact_of_an_accepted_update_is_told() {
    let another_hash = FailingInstaller::downloading(Some(vec![7]));

    let texts = texts_shown(verified_update("0.5.0"), &another_hash, true);

    assert_eq!(
        texts,
        ["0.5.0 not installed"],
        "an artifact with another hash must be told once"
    );
    assert!(
        !another_hash.tried_to_install(),
        "an artifact with another hash must not be installed"
    );
}

#[test]
fn failed_install_of_an_accepted_update_is_told() {
    let artifact = vec![7];
    let sha256 = AwsLcSha256
        .sha256(&artifact)
        .expect("the SHA-256 of the artifact");
    let installer = FailingInstaller::downloading(Some(artifact));

    let texts = texts_shown(
        verified_update_naming(sha256, 1, "0.5.0", None),
        &installer,
        true,
    );

    assert_eq!(
        (installer.tried_to_install(), texts),
        (true, vec!["0.5.0 not installed".to_owned()]),
        "an install that was tried and failed must be told once"
    );
}

#[test]
fn declined_update_tells_nothing() {
    let installer = FailingInstaller::downloading(None);

    let texts = texts_shown(verified_update("0.5.0"), &installer, false);

    assert!(
        texts.is_empty(),
        "a user who picks \"Later\" must be told nothing more, got {texts:?}"
    );
}
