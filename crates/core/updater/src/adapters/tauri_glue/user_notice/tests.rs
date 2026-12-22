// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A text that nobody answers, shown by a prompt that waits for the user.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use super::tell;
use crate::domain::ReleaseVersion;
use crate::ports::UpdatePrompt;

/// The longest that the test waits for what must come at once, on a computer under load.
const LIMIT: Duration = Duration::from_secs(20);

/// A prompt that says which days it shows and then waits until the user answers.
struct WaitingPrompt {
    shown: Sender<u64>,
    answer: Mutex<Receiver<()>>,
}

impl UpdatePrompt for WaitingPrompt {
    fn confirm(&self, _version: &ReleaseVersion, _notes: Option<&str>) -> bool {
        false
    }

    fn warn_unconfirmed(&self, days: u64) {
        self.shown.send(days).expect("the test reads what is shown");
        // It ends when the test ends, which drops the other side.
        let _ = self.answer.lock().expect("the answer").recv();
    }

    fn warn_not_installed(&self, _version: &ReleaseVersion) {}
}

#[test]
fn text_without_an_answer_does_not_stop_the_checks() {
    let (shown, days_shown) = channel();
    let (_unanswered, answer) = channel();
    let (returned, has_returned) = channel();
    let prompt: Arc<dyn UpdatePrompt + Send + Sync> = Arc::new(WaitingPrompt {
        shown,
        answer: Mutex::new(answer),
    });

    thread::spawn(move || {
        tell(&prompt, |prompt| prompt.warn_unconfirmed(14));
        let _ = returned.send(());
    });

    assert_eq!(
        days_shown.recv_timeout(LIMIT),
        Ok(14),
        "the text must be shown to the user"
    );
    assert_eq!(
        has_returned.recv_timeout(LIMIT),
        Ok(()),
        "the checks must go on while the text waits for the user"
    );
}
