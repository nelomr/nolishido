// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A thread of its own for each request. A lookup or the check of a certificate can block the
//! thread that it runs on, and here that is never one of the caller.

use std::convert::Infallible;
use std::future::poll_fn;
use std::pin::pin;
use std::task::Poll;
use std::thread;

use tokio::runtime::Builder;
use tokio::sync::oneshot::{self, Sender};

use crate::RequestError;

/// Keeps the thread of a request until it is dropped.
pub(crate) type ThreadHold = Sender<Infallible>;

/// What the caller waits for: a result, with the hold on the thread that it still needs.
type Held<T> = Result<(T, ThreadHold), RequestError>;

/// What `exchange` gives on a thread of its own, with a runtime of its own. The thread goes on until
/// the hold is dropped, since what it gives may still need its runtime. When nobody waits for this
/// any more, `exchange` is dropped as soon as its thread is not blocked.
///
/// # Errors
///
/// That of `exchange`; [`RequestError::NotConnected`] when the system gives no thread or no runtime,
/// and [`RequestError::NoReply`] when the thread ends with no answer.
pub(crate) async fn on_a_thread<T, F>(exchange: F) -> Held<T>
where
    T: Send + 'static,
    F: Future<Output = Result<T, RequestError>> + Send + 'static,
{
    let (caller, answer) = oneshot::channel();
    thread::Builder::new()
        .name("https request".to_owned())
        .spawn(move || run(exchange, caller))
        .map_err(|_| RequestError::NotConnected)?;
    answer.await.unwrap_or(Err(RequestError::NoReply))
}

/// Runs `exchange` for `caller` on this thread, until nothing needs it.
fn run<T>(exchange: impl Future<Output = Result<T, RequestError>>, caller: Sender<Held<T>>) {
    match Builder::new_current_thread().enable_all().build() {
        Ok(runtime) => runtime.block_on(serve(exchange, caller)),
        Err(_) => drop(caller.send(Err(RequestError::NotConnected))),
    }
}

/// Gives the result of `exchange` to `caller`, and waits until its hold is dropped.
async fn serve<T>(
    exchange: impl Future<Output = Result<T, RequestError>>,
    mut caller: Sender<Held<T>>,
) {
    let Some(result) = while_awaited(exchange, &mut caller).await else {
        return;
    };
    let (hold, dropped) = oneshot::channel();
    // A failure drops the hold here, and so does a caller that has just stopped waiting.
    drop(caller.send(result.map(|given| (given, hold))));
    let _ = dropped.await;
}

/// What `exchange` gives, or none once `caller` waits no more.
///
/// The bytes of a request are written by another task of this runtime, which has one thread: that
/// task cannot run during a poll of `exchange`, nor after a poll that ends here with none, since the
/// runtime is then dropped. So a poll that was blocked while the caller left sends nothing.
async fn while_awaited<T, A>(
    exchange: impl Future<Output = T>,
    caller: &mut Sender<A>,
) -> Option<T> {
    let mut exchange = pin!(exchange);
    poll_fn(|context| {
        let given = exchange.as_mut().poll(context);
        // This asks to be woken when the caller leaves. It can also say "pending" only because the
        // poll above has used up the turn of this task, so it is not what decides.
        let _ = caller.poll_closed(context);
        if caller.is_closed() {
            Poll::Ready(None)
        } else {
            given.map(Some)
        }
    })
    .await
}
