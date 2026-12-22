// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An optional member of a JSON object, where `null` does not stand for a member left out.

use serde::{Deserialize, Deserializer};

/// The value of an optional member that is there: `null` is refused as any other value of another
/// type, where `Option` alone reads it as a member left out.
pub(super) fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}
