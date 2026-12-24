// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! From a planned request to its reply, or to why there is none.

use std::time::Duration;

use nolishido_engine::{HttpReply, NoReply, PlannedRequest};

use crate::RequestError;
use crate::host_client::{HostClient, HostReply};

#[cfg(test)]
mod tests;

/// The longest that a run may take, from the lookup of the name to the last byte of the body.
const RUN_LIMIT: Duration = Duration::from_secs(30);

/// The reply of the host of `request`, which is asked once.
///
/// # Errors
///
/// The [`NoReply`] that says why there is none.
pub(crate) async fn reply_to(
    client: &impl HostClient,
    request: &PlannedRequest,
) -> Result<HttpReply, NoReply> {
    let host = request.host().as_str();
    let head = client
        .get(host, path_of(request), RUN_LIMIT)
        .await
        .map_err(why_no_reply)?;
    let reply = without_body(&head);
    if !reply.needs_body() {
        return Ok(reply);
    }
    let body = head
        .body(HttpReply::MOST_BODY_BYTES)
        .await
        .map_err(why_no_reply)?;
    Ok(reply.with_body(body))
}

/// The path of `request` with its query: its address without `https://` and its host. It is empty when the
/// address does not begin so, and then the client refuses it.
fn path_of(request: &PlannedRequest) -> &str {
    request
        .address()
        .strip_prefix("https://")
        .and_then(|rest| rest.strip_prefix(request.host().as_str()))
        .unwrap_or_default()
}

/// The reply that `head` begins, with no body.
fn without_body(head: &impl HostReply) -> HttpReply {
    let mut reply = HttpReply::new(head.status(), Vec::new());
    if let Some(content_type) = head.content_type() {
        reply = reply.with_content_type(content_type);
    }
    if let Some(retry_after) = head.retry_after() {
        reply = reply.with_retry_after(retry_after);
    }
    reply
}

/// Why there is no reply when the client fails with `error`. The request may have left, unless the client is
/// certain that nothing was sent.
fn why_no_reply(error: RequestError) -> NoReply {
    match error {
        RequestError::BodyTooLong => NoReply::BodyTooLong,
        _ if error.nothing_was_sent() => NoReply::NotSent,
        _ => NoReply::Unanswered,
    }
}
