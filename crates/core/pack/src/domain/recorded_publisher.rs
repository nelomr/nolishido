// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A pack keeps its publisher: the publisher of the manifest against the one recorded for the full
//! pack id.

use nolishido_trust::{PublisherId, Version};

use super::{PackError, SeenPack};

/// Accepts `publisher` when it is the `recorded` one, letter by letter. With none recorded, accepts
/// a pack never `seen`, and one seen before only when `version` is both the highest version seen and
/// the floor of the current keys of `publisher`.
///
/// # Errors
///
/// [`PackError::PublisherChanged`] when `recorded` is another publisher;
/// [`PackError::PublisherNotRecorded`] when none is recorded and the pack was seen before, unless
/// `version` is the highest version seen and that floor.
pub(crate) fn require_recorded_publisher(
    recorded: Option<&PublisherId>,
    publisher: &PublisherId,
    version: Version,
    seen: &SeenPack,
) -> Result<(), PackError> {
    match recorded {
        Some(recorded) if recorded == publisher => Ok(()),
        Some(_) => Err(PackError::PublisherChanged),
        None if seen.highest.is_some()
            && (seen.highest, seen.floor) != (Some(version), Some(version)) =>
        {
            Err(PackError::PublisherNotRecorded)
        }
        None => Ok(()),
    }
}
