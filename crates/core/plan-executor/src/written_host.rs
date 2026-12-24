// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A host whose replies a test writes and that notes what it is asked, a clock that a test sets, and
//! the plans that are run over them: those of the sample pack of `nolishido-pack`, signed in the test,
//! with the response recorded for it.

use std::future::ready;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use nolishido_engine::{Engine, InputGuard, Plan, PlanRequest, Timestamp, ValueCheck};
use nolishido_pack::VerifiedPack;
use nolishido_trust::Clock;
use serde_json::Value;
use tokio::runtime::Builder;

use crate::RequestError;
use crate::host_client::{HostClient, HostReply};
use signed_pack::{PUBLISHER_KEYS, loaded, loaded_signed_by};

#[path = "../../engine/tests/question_plan/signed_pack.rs"]
mod signed_pack;

const SAMPLE_PACK: &str = include_str!("../../pack/tests/golden/sample_pack.json");
const SAMPLE_PREVIEWS: &str = include_str!("../../pack/tests/golden/sample_previews.json");

/// What `test` gives, on a runtime such as an app has. TLS has its provider, as in an app.
pub(crate) fn on_runtime<T>(test: impl Future<Output = T>) -> T {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("a runtime")
        .block_on(test)
}

/// A reply that a test writes: its head, and what comes when its body is asked for.
#[derive(Clone)]
pub(crate) struct WrittenReply {
    pub(crate) status: u16,
    pub(crate) content_type: Option<&'static str>,
    pub(crate) retry_after: Option<&'static str>,
    pub(crate) body: Result<Vec<u8>, RequestError>,
}

impl WrittenReply {
    /// The reply of status 200 and type `application/json`, with `body` or the failure in its place.
    pub(crate) fn json(body: Result<Vec<u8>, RequestError>) -> Self {
        Self {
            status: 200,
            content_type: Some("application/json"),
            retry_after: None,
            body,
        }
    }
}

/// One request, as the host was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Asked {
    pub(crate) host: String,
    pub(crate) path: String,
    pub(crate) time_limit: Duration,
}

/// What a host was asked, in order.
#[derive(Default)]
struct Notes {
    requests: Vec<Asked>,
    /// The limit of each body that was asked for.
    body_limits: Vec<usize>,
}

/// The notes of a host, which each of its replies writes too.
#[derive(Clone, Default)]
struct SharedNotes(Arc<Mutex<Notes>>);

impl SharedNotes {
    fn open(&self) -> MutexGuard<'_, Notes> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A host that gives the same reply, or fails in the same way, however often it is asked.
pub(crate) struct WrittenHost {
    reply: Result<WrittenReply, RequestError>,
    notes: SharedNotes,
    /// The clock that is set when a body is asked for, and to what.
    clock: Option<(WrittenClock, u64)>,
}

impl WrittenHost {
    /// The host that gives `reply`, or that fails before there is any.
    pub(crate) fn new(reply: Result<WrittenReply, RequestError>) -> Self {
        Self {
            reply,
            notes: SharedNotes::default(),
            clock: None,
        }
    }

    /// This host, which sets `clock` to `seconds` when a body is asked for.
    pub(crate) fn setting(self, clock: &WrittenClock, seconds: u64) -> Self {
        Self {
            clock: Some((clock.clone(), seconds)),
            ..self
        }
    }

    /// The requests that came, in order.
    pub(crate) fn asked(&self) -> Vec<Asked> {
        self.notes.open().requests.clone()
    }

    /// The limit of each body that was asked for, in order.
    pub(crate) fn body_limits(&self) -> Vec<usize> {
        self.notes.open().body_limits.clone()
    }
}

impl HostClient for WrittenHost {
    type Reply = GivenReply;

    fn get(
        &self,
        host: &str,
        path: &str,
        time_limit: Duration,
    ) -> impl Future<Output = Result<GivenReply, RequestError>> + Send {
        self.notes.open().requests.push(Asked {
            host: host.to_owned(),
            path: path.to_owned(),
            time_limit,
        });
        ready(self.reply.clone().map(|written| GivenReply {
            written,
            notes: self.notes.clone(),
            clock: self.clock.clone(),
        }))
    }
}

/// A reply that a [`WrittenHost`] gave.
pub(crate) struct GivenReply {
    written: WrittenReply,
    notes: SharedNotes,
    clock: Option<(WrittenClock, u64)>,
}

impl HostReply for GivenReply {
    fn status(&self) -> u16 {
        self.written.status
    }

    fn content_type(&self) -> Option<&str> {
        self.written.content_type
    }

    fn retry_after(&self) -> Option<&str> {
        self.written.retry_after
    }

    fn body(self, most: usize) -> impl Future<Output = Result<Vec<u8>, RequestError>> + Send {
        self.notes.open().body_limits.push(most);
        if let Some((clock, seconds)) = &self.clock {
            clock.set(*seconds);
        }
        ready(self.written.body)
    }
}

/// A clock that says what it was last set to.
#[derive(Clone)]
pub(crate) struct WrittenClock(Arc<AtomicU64>);

impl WrittenClock {
    /// The clock that says `seconds`.
    pub(crate) fn at(seconds: u64) -> Self {
        Self(Arc::new(AtomicU64::new(seconds)))
    }

    fn set(&self, seconds: u64) {
        self.0.store(seconds, Ordering::SeqCst);
    }
}

impl Clock for WrittenClock {
    fn now(&self) -> Timestamp {
        Timestamp::new(self.0.load(Ordering::SeqCst))
    }
}

/// The sample pack of a library, version 1, of the host `api.example.org`. Each call loads the same
/// signed bytes again.
pub(crate) fn sample_pack() -> Arc<VerifiedPack> {
    sample_pack_with(|_| {})
}

/// The manifest of [`sample_pack`], signed by the other key of its publisher.
pub(crate) fn sample_pack_signed_again() -> Arc<VerifiedPack> {
    loaded_signed_by(
        &PUBLISHER_KEYS[1],
        &sample_manifest(),
        &sample_engine().modules(),
    )
    .expect("the pack signed again loads")
}

/// Version 2 of [`sample_pack`].
pub(crate) fn sample_pack_of_version_2() -> Arc<VerifiedPack> {
    sample_pack_with(|manifest| manifest["version"] = 2.into())
}

/// The sample pack with the host `api.localhost`, a name of this computer.
pub(crate) fn sample_pack_of_this_computer() -> Arc<VerifiedPack> {
    sample_pack_with(|manifest| manifest["api"]["hosts"][0] = "api.localhost".into())
}

/// The sample pack changed by `edit`, signed by the first key of its publisher and loaded.
fn sample_pack_with(edit: impl FnOnce(&mut Value)) -> Arc<VerifiedPack> {
    let mut manifest = sample_manifest();
    edit(&mut manifest);
    loaded(&manifest, &sample_engine().modules()).expect("the sample pack loads")
}

fn sample_manifest() -> Value {
    serde_json::from_str(SAMPLE_PACK).expect("the sample pack is JSON")
}

/// An engine with the one module that the sample pack requires, whose check denies nothing.
fn sample_engine() -> Engine {
    Engine::new(
        InputGuard::new(vec![]),
        vec![ValueCheck::new("sample-module", |_, _| true)],
    )
}

/// The plan in `en` of the type `type_id` of `pack`, with the values `given` by input name.
pub(crate) fn planned(pack: &Arc<VerifiedPack>, type_id: &str, given: &[(&str, &str)]) -> Plan {
    let inputs = given
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    sample_engine()
        .plan(pack, &PlanRequest::new(type_id, "en", &inputs))
        .expect("the question is planned")
}

/// A response as it was recorded, and the lines of its answer.
pub(crate) struct RecordedAnswer {
    pub(crate) response: Vec<u8>,
    pub(crate) lines: Vec<String>,
}

/// The response of two loans that is recorded for `branch-loans`.
pub(crate) fn recorded_loans() -> RecordedAnswer {
    let previews: Value = serde_json::from_str(SAMPLE_PREVIEWS).expect("the previews are JSON");
    let answer = previews["answers"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|answer| answer["type"] == "branch-loans" && answer["refused"] == false)
        .expect("two loans are recorded");
    let text_of = |value: &Value| value.as_str().expect("a text").to_owned();
    RecordedAnswer {
        response: text_of(&answer["response"]).into_bytes(),
        lines: answer["lines"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|line| text_of(&line["text"]))
            .collect(),
    }
}
