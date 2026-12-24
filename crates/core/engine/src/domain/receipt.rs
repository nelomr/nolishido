// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::fmt;

use nolishido_trust::{ApiHost, PackId, PublisherId, Timestamp, Version};

use super::Cost;

/// What a run asked, when, and whether a payment went. It holds nothing of the reply nor of the payment, nor
/// a value that was sent in the query; one that was sent in the path stays in the path.
///
/// It is a note for its owner and no proof for others. Two runs of the same question type in the same second
/// can give equal receipts, so a history needs an id of its own for each run.
///
/// Its `Debug` says its type and the number of requests.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Receipt {
    /// The publisher of the pack.
    pub publisher: PublisherId,
    /// The id of the pack.
    pub pack: PackId,
    /// The version of the pack.
    pub version: Version,
    /// The id of the question type.
    pub type_id: String,
    /// When the run ended, as whoever ended it said.
    pub at: Timestamp,
    /// The requests that left, or may have, in order. One that was sent again with a payment is here twice,
    /// and the first time it failed.
    pub requests: Vec<SentRequest>,
}

impl fmt::Debug for Receipt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Receipt")
            .field("requests", &self.requests.len())
            .finish_non_exhaustive()
    }
}

/// A request that left, or may have. Its `Debug` says its type alone.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SentRequest {
    /// The host that was asked.
    pub host: ApiHost,
    /// The path that was asked, as it was sent, with no query.
    pub path: String,
    /// Whether it gave an answer. A refusal of the type's own rules is one.
    pub succeeded: bool,
    /// Whether a payment went with it.
    pub cost: Cost,
}

impl fmt::Debug for SentRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SentRequest")
            .finish_non_exhaustive()
    }
}
