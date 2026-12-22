// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A pack keeps its publisher: the publisher of the manifest against the one recorded for the full
//! pack id.

use nolishido_trust::{PublisherId, Version};

use super::PackError;

/// Accepts `publisher` when it is the `recorded` one, letter by letter. With none recorded, accepts
/// it unless `highest`, the highest version seen, is lower than `version`: a pack seen before has a
/// record.
///
/// # Errors
///
/// [`PackError::PublisherChanged`] when `recorded` is another publisher;
/// [`PackError::PublisherNotRecorded`] when none is recorded and `highest` is lower than `version`.
pub(crate) fn require_recorded_publisher(
    recorded: Option<&PublisherId>,
    publisher: &PublisherId,
    version: Version,
    highest: Option<Version>,
) -> Result<(), PackError> {
    match recorded {
        Some(recorded) if recorded == publisher => Ok(()),
        Some(_) => Err(PackError::PublisherChanged),
        None if highest.is_some_and(|seen| seen < version) => Err(PackError::PublisherNotRecorded),
        None => Ok(()),
    }
}
