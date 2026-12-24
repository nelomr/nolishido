// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_pack::PreviewError;

use super::NoReply;

/// Why a run gave no answer. It holds nothing of the text of a reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Failure {
    /// The request never left. When it was sent again with a payment, the payment never left.
    NotSent,
    /// The request left, or may have, and no whole reply came.
    Unanswered,
    /// The reply asks for a payment: status 402.
    PaymentAsked,
    /// The reply says that too many requests were sent: status 429.
    #[non_exhaustive]
    TooManyRequests {
        /// The seconds to wait before asking again, from 0 to 86,400; nothing when the reply does not say
        /// them so. Nothing waits nor asks again by itself.
        retry_after: Option<u32>,
    },
    /// The reply has another status than 200, a redirect or another success included.
    #[non_exhaustive]
    Status {
        /// The status.
        status: u16,
    },
    /// The reply of status 200 is not of the type `application/json`.
    NotJson,
    /// The reply, or the answer to it, is over a limit.
    TooLarge,
    /// The reply cannot be read as the response of the question type.
    Unreadable,
}

impl Failure {
    /// The stable code of this failure: `Run.` followed by its name.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotSent => "Run.NotSent",
            Self::Unanswered => "Run.Unanswered",
            Self::PaymentAsked => "Run.PaymentAsked",
            Self::TooManyRequests { .. } => "Run.TooManyRequests",
            Self::Status { .. } => "Run.Status",
            Self::NotJson => "Run.NotJson",
            Self::TooLarge => "Run.TooLarge",
            Self::Unreadable => "Run.Unreadable",
        }
    }

    /// The failure of a run with no reply.
    pub(super) fn of_no_reply(no_reply: NoReply) -> Self {
        match no_reply {
            NoReply::NotSent => Self::NotSent,
            NoReply::Unanswered => Self::Unanswered,
            NoReply::BodyTooLong => Self::TooLarge,
        }
    }

    /// The failure of a run whose response an answer refuses with `error`.
    pub(super) fn of_response(error: &PreviewError) -> Self {
        match error {
            PreviewError::Limit => Self::TooLarge,
            _ => Self::Unreadable,
        }
    }
}
